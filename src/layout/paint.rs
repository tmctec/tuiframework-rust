use super::geometry::{horizontal_offset, inset, vertical_offset};
use super::rich::Attributes;
use super::*;
use crate::overlays::Paint;
use ratatui::style::Color;
use ratatui::style::Modifier;
use ratatui::text::StyledGrapheme;
use unicode_width::UnicodeWidthStr;

impl FlexBox {
    pub(super) fn paint(
        &self,
        area: Rect,
        clip: Rect,
        buffer: &mut Buffer,
        attrs: &mut Attributes,
    ) -> GridGeometry {
        let geometry = self.geometry(area);
        self.decoration.paint(area, clip, buffer, &self.effects);
        attrs.group(
            self.decoration.inner(area).intersection(clip),
            &self.effects,
        );
        let inside = geometry.content.intersection(clip);
        for (track, bounds) in self.tracks.iter().zip(&geometry.tracks) {
            let track_style = track.decoration.resolved(self.decoration);
            track_style.paint(bounds.outer, inside, buffer, &track.effects);
            attrs.group(bounds.content.intersection(inside), &track.effects);
            for (cell, bounds) in track.cells.iter().zip(&bounds.cells) {
                if bounds.outer.is_empty() {
                    continue;
                }
                let visible = bounds.visible.intersection(inside);
                let mut style = cell.decoration.resolved(track_style);
                if cell.effects.underline > 0 {
                    style.text = style.text.add_modifier(Modifier::UNDERLINED);
                }
                style.paint(bounds.outer, visible, buffer, &cell.effects);
                let area = bounds.content;
                let clip = visible.intersection(area);
                let mut target = TextTarget {
                    style,
                    area,
                    visible,
                    buffer,
                    attrs,
                    effects: &cell.effects,
                };
                match &cell.content {
                    Content::Text(text) => target.draw_text(text),
                    Content::Generator(generate) => target.draw_text(&generate(*bounds)),
                    Content::Ansi(s) => target.draw_ansi(s),
                    Content::Grid(grid) => {
                        grid.paint(area, clip, buffer, attrs);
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
            container_lines(track_style, bounds.content.intersection(inside), buffer);
        }
        container_lines(self.decoration, inside, buffer);
        geometry
    }
}

fn container_lines(style: BoxStyle, area: Rect, buffer: &mut Buffer) {
    let lines = style.text.add_modifier & (Modifier::UNDERLINED | Modifier::CROSSED_OUT);
    if !area.is_empty() && !lines.is_empty() {
        buffer.set_style(area, Style::new().add_modifier(lines));
    }
}

impl BoxStyle {
    fn paint(self, area: Rect, clip: Rect, buffer: &mut Buffer, effects: &TextEffects) {
        let mut frame = inset(area, self.margin);
        let sides = self.border_padding();
        frame.width = frame.width.max(
            sides
                .left
                .saturating_add(sides.right)
                .saturating_add(self.padding.left)
                .saturating_add(self.padding.right),
        );
        if area.height
            < self
                .margin
                .top
                .saturating_add(self.margin.bottom)
                .saturating_add(sides.top)
                .saturating_add(sides.bottom)
        {
            frame.height = sides
                .top
                .saturating_add(sides.bottom)
                .saturating_add(self.padding.top)
                .saturating_add(self.padding.bottom)
                .saturating_add(1);
        }
        let outer = area.intersection(clip);
        if !outer.is_empty() {
            if let Some(ch) = self.margin_char {
                for pos in outer.positions().filter(|pos| !frame.contains(*pos)) {
                    buffer[pos].set_char(ch);
                }
            }
        }
        let visible = frame.intersection(outer);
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
                if let Some(color) = self.text.underline_color {
                    cell.underline_color = color;
                }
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
                if effects.border_gradient.len() > 1 {
                    let (w, h) = (usize::from(frame.width), usize::from(frame.height));
                    let (x, y) = (usize::from(p.x - frame.x), usize::from(p.y - frame.y));
                    let total = (w + h) * 2;
                    let index = if top {
                        x
                    } else if bottom {
                        w + h + w + 1 - x
                    } else if left {
                        total - y
                    } else {
                        w + 1 + y
                    };
                    let stops = &effects.border_gradient;
                    let segments = stops.len() - 1;
                    let mut start = 0;
                    for i in 0..segments {
                        let count = total / segments + usize::from(i < total % segments);
                        if index < start + count || i + 1 == segments {
                            buffer[p].set_fg(crate::styles::blend(
                                stops[i],
                                stops[i + 1],
                                index.saturating_sub(start) as f64
                                    / count.saturating_sub(1).max(1) as f64,
                            ));
                            break;
                        }
                        start += count;
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Glyph<'a> {
    symbol: &'a str,
    style: Style,
    paint: Option<&'a Paint>,
}
impl<'a> From<StyledGrapheme<'a>> for Glyph<'a> {
    fn from(g: StyledGrapheme<'a>) -> Self {
        Self {
            symbol: g.symbol,
            style: g.style,
            paint: None,
        }
    }
}
struct Wrapped<'a> {
    width: usize,
    glyphs: Vec<Glyph<'a>>,
}

impl<'a> Wrapped<'a> {
    fn new() -> Self {
        Self {
            width: 0,
            glyphs: Vec::new(),
        }
    }
    fn add(&mut self, glyph: Glyph<'a>) {
        self.width += glyph.symbol.width();
        self.glyphs.push(glyph);
    }
    fn append(&mut self, other: &mut Self) {
        self.width += std::mem::take(&mut other.width);
        self.glyphs.append(&mut other.glyphs);
    }
}

fn wrap_line<'a>(glyphs: impl Iterator<Item = Glyph<'a>>, limit: usize) -> Vec<Wrapped<'a>> {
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
                space.add(Glyph {
                    symbol: " ",
                    ..glyph
                });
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
        let glyphs = || line.styled_graphemes(text.style).map(Glyph::from);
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

struct TextTarget<'a> {
    style: BoxStyle,
    area: Rect,
    visible: Rect,
    buffer: &'a mut Buffer,
    attrs: &'a mut Attributes,
    effects: &'a TextEffects,
}
impl TextTarget<'_> {
    fn draw_text(&mut self, text: &Text<'_>) {
        if self.visible.intersection(self.area).is_empty() {
            return;
        }
        self.draw_rows(fitted_rows(
            text,
            self.area.width,
            self.area.height,
            self.style.horizontal,
        ));
    }
    fn draw_ansi(&mut self, input: &str) {
        if self.visible.intersection(self.area).is_empty() {
            return;
        }
        let content =
            crate::overlays::parse_ansi_lines(&input.replace("\t", "    ").replace("\r\n", "\n"));
        let mut rows = Vec::new();
        for line in &content {
            let glyphs = line.iter().filter(|c| c.width > 0).map(|c| {
                let mut style = c.paint.style();
                if c.paint.foreground == Color::Reset {
                    style.fg = None;
                }
                if c.paint.background == Color::Reset {
                    style.bg = None;
                }
                if c.paint.underline_color == Color::Reset {
                    style.underline_color = None;
                }
                Glyph {
                    symbol: c.symbol.as_str(),
                    style,
                    paint: Some(&c.paint),
                }
            });
            for row in wrap_line(glyphs, self.area.width.into()) {
                rows.push((row, self.style.horizontal));
                if rows.len() == usize::from(self.area.height) {
                    break;
                }
            }
            if rows.len() == usize::from(self.area.height) {
                break;
            }
        }
        self.draw_rows(rows);
    }
    fn draw_rows(&mut self, rows: Vec<(Wrapped<'_>, Alignment)>) {
        let (area, visible, style) = (self.area, self.visible, self.style);
        let clip = visible.intersection(area);
        let buffer = &mut self.buffer;
        let top = area.y + vertical_offset(area.height - rows.len() as u16, style.vertical);
        let line_count = rows.len();
        for (n, (row, align)) in rows.into_iter().enumerate() {
            let y = top + n as u16;
            if y < clip.y || y >= clip.bottom() {
                continue;
            }
            let w = row.width.min(usize::from(area.width)) as u16;
            let mut x = area.x + horizontal_offset(area.width - w, align, false);
            if !self.effects.hyperlink.is_empty() && line_count > 1 {
                let start = if n == 0 { x.max(visible.x) } else { visible.x };
                let end = if n + 1 == line_count {
                    x.saturating_add(w).min(visible.right())
                } else {
                    visible.right()
                };
                self.attrs.group(
                    Rect::new(start, y, end.saturating_sub(start), 1),
                    self.effects,
                );
            }
            if let Some(ch) = style.padding_char {
                for col in (x.saturating_sub(style.padding.left)..x).chain(
                    x.saturating_add(w)..x.saturating_add(w).saturating_add(style.padding.right),
                ) {
                    if visible.contains(Position::new(col, y)) {
                        buffer[(col, y)].set_char(ch);
                    }
                }
            }
            for glyph in row.glyphs {
                let width = glyph.symbol.width() as u16;
                let end = x.saturating_add(width);
                if end > clip.right() {
                    break;
                }
                if width != 0 && x >= clip.x {
                    let p = Position::new(x, y);
                    self.attrs
                        .set(p, &self.effects.hyperlink, self.effects.underline);
                    if let Some(paint) = glyph.paint {
                        self.attrs.set(p, &paint.hyperlink, paint.underline);
                    }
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
}
