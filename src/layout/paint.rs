use super::geometry::{horizontal_offset, inset, vertical_offset};
use super::*;
use ratatui::style::Modifier;
use ratatui::text::StyledGrapheme;
use unicode_width::UnicodeWidthStr;

impl FlexBox {
    pub(super) fn paint(&self, area: Rect, clip: Rect, buffer: &mut Buffer) -> GridGeometry {
        let geometry = self.geometry(area);
        self.decoration.paint(area, clip, buffer);
        let inside = geometry.content.intersection(clip);
        for (track, bounds) in self.tracks.iter().zip(&geometry.tracks) {
            let track_style = track.decoration.resolved(self.decoration);
            track_style.paint(bounds.outer, inside, buffer);
            for (cell, bounds) in track.cells.iter().zip(&bounds.cells) {
                if bounds.outer.is_empty() {
                    continue;
                }
                let visible = bounds.visible.intersection(inside);
                let style = cell.decoration.resolved(track_style);
                style.paint(bounds.outer, visible, buffer);
                let area = bounds.content;
                let clip = visible.intersection(area);
                match &cell.content {
                    Content::Text(text) => draw_text(text, style, area, clip, buffer),
                    Content::Generator(generate) => {
                        let text = generate(area.width, area.height);
                        draw_text(&text, style, area, clip, buffer);
                    }
                    Content::Grid(grid) => {
                        grid.paint(area, clip, buffer);
                    }
                    Content::Widget(draw) if !clip.is_empty() => {
                        // A widget can write throughout its buffer. Isolate it from sibling cells.
                        let mut surface = Buffer::empty(clip);
                        draw(clip, &mut surface);
                        for p in clip.positions() {
                            buffer[p] = surface[p].clone();
                        }
                    }
                    Content::Widget(_) => {}
                }
            }
        }
        geometry
    }
}

impl BoxStyle {
    fn paint(self, area: Rect, clip: Rect, buffer: &mut Buffer) {
        let frame = inset(area, self.margin);
        let visible = frame.intersection(clip);
        if visible.is_empty() {
            return;
        }
        let inside = inset(frame, self.border_padding());
        let fill = inside.intersection(visible);
        if !fill.is_empty() {
            for p in fill.positions() {
                let cell = &mut buffer[p];
                let bg = self.text.bg.unwrap_or(cell.bg);
                cell.reset();
                cell.set_bg(bg);
            }
        }
        if let Some(border) = self.border {
            let symbols = border.kind.to_border_set();
            for p in visible.positions() {
                let top = border.sides.contains(Borders::TOP) && p.y == frame.top();
                let bottom = border.sides.contains(Borders::BOTTOM) && p.y + 1 == frame.bottom();
                let left = border.sides.contains(Borders::LEFT) && p.x == frame.left();
                let right = border.sides.contains(Borders::RIGHT) && p.x + 1 == frame.right();
                let glyph = match (top, bottom, left, right) {
                    (true, _, true, _) => symbols.top_left,
                    (true, _, _, true) => symbols.top_right,
                    (true, _, _, _) => symbols.horizontal_top,
                    (_, true, true, _) => symbols.bottom_left,
                    (_, true, _, true) => symbols.bottom_right,
                    (_, true, _, _) => symbols.horizontal_bottom,
                    (_, _, true, _) => symbols.vertical_left,
                    (_, _, _, true) => symbols.vertical_right,
                    _ => continue,
                };
                buffer[p]
                    .set_symbol(if border.hidden { " " } else { glyph })
                    .set_style(border.style);
            }
        }
    }
}

struct Wrapped<'a> {
    width: usize,
    glyphs: Vec<StyledGrapheme<'a>>,
}

impl<'a> Wrapped<'a> {
    fn new() -> Self {
        Self {
            width: 0,
            glyphs: Vec::new(),
        }
    }
    fn add(&mut self, glyph: StyledGrapheme<'a>) {
        self.width += glyph.symbol.width();
        self.glyphs.push(glyph);
    }
    fn append(&mut self, other: &mut Self) {
        self.width += std::mem::take(&mut other.width);
        self.glyphs.append(&mut other.glyphs);
    }
}

fn wrap_line<'a>(
    glyphs: impl Iterator<Item = StyledGrapheme<'a>>,
    limit: usize,
) -> Vec<Wrapped<'a>> {
    let mut rows = Vec::new();
    let mut row = Wrapped::new();
    let mut word = Wrapped::new();
    let mut space = Wrapped::new();
    let flush = |row: &mut Wrapped<'a>, word: &mut Wrapped<'a>, space: &mut Wrapped<'a>| {
        if !word.glyphs.is_empty() {
            row.append(space);
            row.append(word);
        }
    };
    for glyph in glyphs {
        let width = glyph.symbol.width();
        let break_space = glyph.symbol == " "
            && glyph.style.bg.is_none()
            && !glyph
                .style
                .add_modifier
                .intersects(Modifier::UNDERLINED | Modifier::REVERSED);
        if glyph.symbol == "\t" || break_space {
            flush(&mut row, &mut word, &mut space);
            for _ in 0..if glyph.symbol == "\t" { 4 } else { 1 } {
                space.add(StyledGrapheme::new(" ", glyph.style));
            }
            continue;
        }
        if glyph.symbol == "-" {
            row.append(&mut space);
            if row.width + word.width + width <= limit {
                row.append(&mut word);
                row.add(glyph);
                continue;
            }
        }
        if word.width + width > limit {
            flush(&mut row, &mut word, &mut space);
        }
        word.add(glyph);
        if row.width + word.width + space.width > limit {
            rows.push(std::mem::replace(&mut row, Wrapped::new()));
            space = Wrapped::new();
        }
    }
    if word.glyphs.is_empty() && row.width + space.width <= limit {
        row.append(&mut space);
    }
    flush(&mut row, &mut word, &mut space);
    rows.push(row);
    rows
}

fn fitted_rows<'a>(
    text: &'a Text<'_>,
    width: u16,
    height: u16,
    horizontal: Alignment,
) -> Vec<(Wrapped<'a>, Alignment)> {
    let mut rows = Vec::new();
    for line in &text.lines {
        let align = line.alignment.or(text.alignment).unwrap_or(horizontal);
        let glyphs = || line.styled_graphemes(text.style);
        let safe = line.width() <= usize::from(width)
            && line.spans.iter().all(|s| !s.content.contains(['\t', '\r']));
        if safe {
            rows.push((
                Wrapped {
                    width: line.width(),
                    glyphs: glyphs().collect(),
                },
                align,
            ));
        } else {
            rows.extend(
                wrap_line(glyphs(), usize::from(width))
                    .into_iter()
                    .map(|row| (row, align)),
            );
        }
        if rows.len() >= usize::from(height) {
            break;
        }
    }
    rows.truncate(usize::from(height));
    rows
}

/// Places styled text in a rectangular block. Every padding cell becomes an explicit space.
/// Cell generators can apply a foreground or text attribute to the complete block.
pub fn place_text(
    text: impl Into<Text<'static>>,
    width: u16,
    height: u16,
    horizontal: Alignment,
    vertical: VerticalAlignment,
) -> Text<'static> {
    use ratatui::text::{Line, Span};
    if width == 0 || height == 0 {
        return Text::default();
    }
    let text = text.into();
    let rows = fitted_rows(&text, width, height, horizontal);
    let top = vertical_offset(height - rows.len() as u16, vertical);
    let blank = Line::raw(" ".repeat(usize::from(width)));
    let mut lines = vec![blank.clone(); usize::from(top)];
    for (row, align) in rows {
        let occupied = row.width.min(usize::from(width)) as u16;
        let left = horizontal_offset(width - occupied, align, false);
        let mut spans = Vec::new();
        if left > 0 {
            spans.push(Span::raw(" ".repeat(usize::from(left))));
        }
        let mut x = left;
        let mut run = String::new();
        let mut style = Style::new();
        for glyph in row.glyphs {
            let w = glyph.symbol.width() as u16;
            if w > width - x {
                break;
            }
            if glyph.style != style && !run.is_empty() {
                spans.push(Span::styled(std::mem::take(&mut run), style));
            }
            style = glyph.style;
            run.push_str(glyph.symbol);
            x += w;
        }
        if !run.is_empty() {
            spans.push(Span::styled(run, style));
        }
        if x < width {
            spans.push(Span::raw(" ".repeat(usize::from(width - x))));
        }
        lines.push(Line::from(spans));
    }
    lines.resize(usize::from(height), blank);
    Text::from(lines)
}

fn draw_text(text: &Text<'_>, style: BoxStyle, area: Rect, clip: Rect, buffer: &mut Buffer) {
    if clip.is_empty() || text.lines.is_empty() {
        return;
    }
    let rows = fitted_rows(text, area.width, area.height, style.horizontal);
    let top = area.y + vertical_offset(area.height - rows.len() as u16, style.vertical);
    for (n, (row, align)) in rows.into_iter().enumerate() {
        let y = top + n as u16;
        if y < clip.y || y >= clip.bottom() {
            continue;
        }
        let w = row.width.min(usize::from(area.width)) as u16;
        let mut x = area.x + horizontal_offset(area.width - w, align, false);
        for glyph in row.glyphs {
            let width = glyph.symbol.width() as u16;
            let end = x.saturating_add(width);
            if end > clip.right() {
                break;
            }
            if width != 0 && x >= clip.x {
                buffer.set_stringn(
                    x,
                    y,
                    glyph.symbol,
                    width as usize,
                    style.text.patch(glyph.style),
                );
            }
            x = end;
        }
    }
}
