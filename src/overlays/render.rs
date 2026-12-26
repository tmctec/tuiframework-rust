use super::{
    calculate_position,
    canvas::{parse_ansi_lines, Cell},
    Overlay,
};
use crate::styles::{blend, Border};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, Widget},
};
use unicode_width::UnicodeWidthStr;

type StyledRow = Vec<Cell>;
fn columns(row: &[Cell]) -> u16 {
    row.iter().map(|c| c.width).fold(0, u16::saturating_add)
}
fn wrap(text: &str, width: u16) -> Vec<StyledRow> {
    let mut rows = Vec::new();
    for line in parse_ansi_lines(text) {
        let mut row = Vec::new();
        let mut used = 0;
        for cell in line {
            if width > 0 && used > 0 && used + cell.width > width {
                if cell.symbol.trim().is_empty() {
                    rows.push(std::mem::take(&mut row));
                    used = 0;
                    continue;
                }
                let at = row.iter().rposition(|c: &Cell| c.symbol.trim().is_empty());
                if let Some(at) = at {
                    let after = row.split_off(at + 1);
                    while row.last().is_some_and(|c| c.symbol.trim().is_empty()) {
                        row.pop();
                    }
                    rows.push(row);
                    row = after;
                } else {
                    rows.push(std::mem::take(&mut row));
                }
                used = columns(&row);
            }
            used += cell.width;
            row.push(cell);
        }
        rows.push(row);
    }
    rows
}
fn paint_rows(rows: &[StyledRow], start: (u16, u16), base: Style, buffer: &mut Buffer) {
    for (dy, row) in rows.iter().enumerate() {
        let y = start.1.saturating_add(dy as u16);
        if y >= buffer.area.bottom() {
            break;
        }
        let mut x = start.0;
        for cell in row {
            if x.saturating_add(cell.width) > buffer.area.right() {
                break;
            }
            let mut style = cell.paint.style();
            if style.fg == Some(Color::Reset) {
                style.fg = None;
            }
            if style.bg == Some(Color::Reset) {
                style.bg = None;
            }
            buffer.set_string(x, y, &cell.symbol, base.patch(style));
            x += cell.width;
        }
    }
}
fn gradient(stops: &[Color], steps: usize, position: usize) -> Color {
    if steps <= stops.len() {
        return stops[position.min(stops.len() - 1)];
    }
    let n = stops.len() - 1;
    let mut start = 0;
    for i in 0..n {
        let count = steps / n + usize::from(i < steps % n);
        if position < start + count {
            return blend(
                stops[i],
                stops[i + 1],
                (position - start) as f64 / count.saturating_sub(1).max(1) as f64,
            );
        }
        start += count;
    }
    stops[n]
}
pub(crate) fn border_gradient(buf: &mut Buffer, area: Rect, colors: &[Color]) {
    let (w, h) = (usize::from(area.width), usize::from(area.height));
    if w < 2 || h < 2 {
        return;
    }
    let total = (w + h) * 2;
    for y in 0..h {
        for x in 0..w {
            let offset = if y == 0 {
                x
            } else if y == h - 1 {
                w + h + (w + 1 - x)
            } else if x == 0 {
                total - y
            } else if x == w - 1 {
                w + 1 + y
            } else {
                continue;
            };
            buf[(area.x + x as u16, area.y + y as u16)].set_fg(gradient(colors, total, offset));
        }
    }
}
impl<M> Overlay<M> {
    fn build_layer(&self, w: u16, h: u16) -> Buffer {
        let (width, height) = self.calculate_dimensions(w, h);
        let frame = &self.frame;
        let sides = if frame.border == Border::None {
            Borders::NONE
        } else {
            frame.sides
        };
        let inset = |side| u16::from(sides.contains(side));
        let left = frame.padding.left.saturating_add(inset(Borders::LEFT));
        let top = frame.padding.top.saturating_add(inset(Borders::TOP));
        let side = left
            .saturating_add(frame.padding.right)
            .saturating_add(inset(Borders::RIGHT));
        let caps = top
            .saturating_add(frame.padding.bottom)
            .saturating_add(inset(Borders::BOTTOM));
        let inner_width = width.saturating_sub(side);
        let title = if self.title.is_empty() {
            vec![]
        } else {
            wrap(&self.title, inner_width)
        };
        let title_rows = if title.is_empty() {
            0
        } else {
            (title.len() as u16).saturating_add(1)
        };
        let grid_height = height.saturating_sub(caps).saturating_sub(title_rows);
        if let Some(build) = &self.builder {
            let mut grid =
                crate::layout::FlexBox::for_area(Rect::new(0, 0, inner_width, grid_height));
            build(&mut grid);
            self.flexbox.replace(Some(grid));
        }
        if let Some(grid) = self.flexbox.borrow_mut().as_mut() {
            grid.area = Rect::new(0, 0, inner_width, grid_height);
        }
        let grid = self.flexbox.borrow();
        let text = if grid.is_some() {
            vec![]
        } else {
            wrap(&self.content, inner_width)
        };
        let body_rows = if grid.is_some() {
            grid_height.max(1)
        } else {
            text.len() as u16
        };
        let extent = title
            .iter()
            .chain(text.iter())
            .map(|row| columns(row))
            .max()
            .unwrap_or(0);
        let area = Rect::new(
            0,
            0,
            width.max(extent.saturating_add(side)),
            height.max(caps.saturating_add(title_rows).saturating_add(body_rows)),
        );
        let mut buf = Buffer::empty(area);
        if let Some(bg) = frame.text.bg {
            buf.set_style(area, Style::new().bg(bg));
        }
        if !sides.is_empty() {
            Block::new()
                .borders(sides)
                .border_set(frame.border.symbols())
                .border_style(frame.border_style)
                .render(area, &mut buf);
            if frame.border_blend.len() >= 2 {
                let area = buf.area;
                border_gradient(&mut buf, area, &frame.border_blend);
            }
        }
        paint_rows(
            &title,
            (left, top),
            frame.text.patch(self.title_style),
            &mut buf,
        );
        let y = top.saturating_add(title_rows);
        if let Some(grid) = grid.as_ref() {
            let inner = Rect::new(left, y, inner_width, grid_height);
            grid.render(inner, &mut buf);
            if let Some(fg) = frame.text.fg {
                for y in inner.y..inner.bottom() {
                    for x in inner.x..inner.right() {
                        if buf[(x, y)].fg == Color::Reset {
                            buf[(x, y)].set_fg(fg);
                        }
                    }
                }
            }
        } else {
            paint_rows(&text, (left, y), frame.text, &mut buf);
        }
        buf
    }
    /// Render a layer over the current viewport and return its visible rectangle.
    pub fn render(&self, area: Rect, buffer: &mut Buffer, fallback: Color) -> Rect {
        let fixed = self.builder.is_none() && self.flexbox.borrow().is_none();
        let dimensions = (area.width, area.height);
        if !fixed
            || !self
                .cache
                .borrow()
                .as_ref()
                .is_some_and(|(size, _)| *size == dimensions)
        {
            let layer = self.build_layer(area.width, area.height);
            self.cache.replace(Some((dimensions, layer)));
        }
        let cache = self.cache.borrow();
        let layer = &cache.as_ref().unwrap().1;
        let (dx, dy) = calculate_position(
            self.position.code(),
            layer.area.width,
            layer.area.height,
            area.width,
            area.height,
        );
        let dest = Rect::new(
            area.x.saturating_add(dx),
            area.y.saturating_add(dy),
            layer.area.width,
            layer.area.height,
        );
        let clip = dest.intersection(area).intersection(buffer.area);
        let fill = self
            .frame
            .text
            .bg
            .filter(|c| *c != Color::Reset)
            .unwrap_or(fallback);
        for y in clip.y..clip.bottom() {
            if clip.x > buffer.area.x && buffer[(clip.x - 1, y)].symbol().width() > 1 {
                buffer[(clip.x - 1, y)].set_symbol(" ");
            }
            // A trailing half of a covered wide glyph retains the glyph's paint.
            if clip.width > 0
                && clip.right() < buffer.area.right()
                && buffer[(clip.right() - 1, y)].symbol().width() > 1
            {
                let style = buffer[(clip.right() - 1, y)].style();
                buffer[(clip.right(), y)].set_symbol(" ").set_style(style);
            }
            for x in clip.x..clip.right() {
                let src = &layer[(x - dest.x, y - dest.y)];
                let cell = &mut buffer[(x, y)];
                cell.clone_from(src);
                if cell.bg == Color::Reset {
                    cell.set_bg(fill);
                }
                if x + 1 == clip.right() && cell.symbol().width() > 1 {
                    cell.set_symbol(" ");
                }
            }
        }
        clip
    }
}
