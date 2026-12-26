use tuiframework::{
    layout::{Alignment, BoxStyle, Cell, FlexBox, Position, Rect, Row, VerticalAlignment},
    ratatui::{
        buffer::Buffer,
        style::{Modifier, Style},
    },
    styles::rgb24,
};
use unicode_width::UnicodeWidthStr;
#[derive(Clone)]
pub struct Table {
    columns: Vec<&'static str>,
    rows: Vec<Vec<&'static str>>,
    col: usize,
    row: usize,
    top: usize,
    filter: String,
    filtered_col: usize,
    sort: Option<(usize, bool)>,
    copies: [Option<String>; 8],
    seed: u64,
}
impl Default for Table {
    fn default() -> Self {
        let mut lines = include_str!("people.csv")
            .lines()
            .map(|s| s.split(',').collect::<Vec<_>>());
        Self {
            columns: lines.next().unwrap(),
            rows: lines.collect(),
            col: 0,
            row: 0,
            top: 0,
            filter: String::new(),
            filtered_col: 0,
            sort: None,
            copies: Default::default(),
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos() as u64
                + 1,
        }
    }
}
impl Table {
    fn visible(&self) -> Vec<&Vec<&'static str>> {
        let needle = self.filter.to_lowercase();
        self.rows
            .iter()
            .filter(|row| row[self.filtered_col].to_lowercase().contains(&needle))
            .collect()
    }
    fn position(&self, h: usize) -> (usize, usize) {
        let n = self.visible().len();
        let row = self.row.min(n.saturating_sub(1));
        let top = self
            .top
            .min(row)
            .max((row + 1).saturating_sub(h))
            .min(n.saturating_sub(h));
        (row, top)
    }
    fn sorted(&mut self, c: usize) {
        let desc = self.sort == Some((c, false));
        self.sort = Some((c, desc));
        self.rows.sort_by(|a, b| {
            let order = a[c].cmp(b[c]);
            if desc {
                order.reverse()
            } else {
                order
            }
        })
    }
    fn filter(&mut self, text: &str) {
        if self.filtered_col != self.col {
            self.filter.clear()
        }
        self.filtered_col = self.col;
        self.filter.push_str(text)
    }
    pub fn key(&mut self, k: &str, area: Rect) {
        let r = self.rect(area);
        let h = r.height.saturating_sub(2) as usize;
        let (row, top) = self.position(h);
        self.top = top;
        match k {
            "down" => self.row = (row + 1).min(self.visible().len().saturating_sub(1)),
            "up" => self.row = row.saturating_sub(1),
            "left" => self.col = self.col.saturating_sub(1),
            "right" => self.col = (self.col + 1).min(self.columns.len() - 1),
            "ctrl+s" => self.sorted(self.col),
            "backspace" => {
                self.filter.pop();
            }
            "space" | "enter" => {
                let value = self.visible().get(row).map(|r| r[self.col].to_owned());
                for v in &mut self.copies {
                    self.seed ^= self.seed << 13;
                    self.seed ^= self.seed >> 7;
                    self.seed ^= self.seed << 17;
                    *v = value.clone().filter(|_| self.seed % 2 == 0)
                }
            }
            _ if k.chars().count() == 1 && k.chars().all(char::is_alphanumeric) => self.filter(k),
            _ => {}
        }
    }
    pub fn paste(&mut self, text: &str) {
        if let Some(v) = text.trim().lines().next() {
            self.filter(v)
        }
    }
    fn rect(&self, area: Rect) -> Rect {
        self.surround(None).geometry(area).tracks[1].cells[1].content
    }
    pub fn click(&mut self, area: Rect, x: u16, y: u16) {
        let r = self.rect(area);
        if !r.contains(Position::new(x, y)) {
            return;
        }
        let h = r.height.saturating_sub(2);
        let (_, top) = self.position(h as usize);
        if let Some((col, _)) = self
            .widths(r.width)
            .into_iter()
            .find(|(_, rect)| x - r.x >= rect.x && x - r.x < rect.right())
        {
            if y == r.y {
                self.sorted(col)
            } else if y - r.y <= h {
                let i = top + usize::from(y - r.y - 1);
                if i < self.visible().len() {
                    self.col = col;
                    self.row = i
                }
            }
        }
    }
    fn widths(&self, w: u16) -> Vec<(usize, Rect)> {
        let min = [4, 5, 5, 2, 5];
        let ratios = [1, 10, 10, 5, 10];
        let mut left = 0;
        while left < self.col && min[left..=self.col].iter().sum::<u16>() > w {
            left += 1
        }
        let mut right = left + 1;
        while right < 5 && min[left..=right].iter().sum::<u16>() <= w {
            right += 1
        }
        let mut row = Row::new();
        for i in left..right {
            row.push(Cell::new(ratios[i], 1).minimum(min[i], 0))
        }
        FlexBox::new()
            .track(row)
            .geometry(Rect::new(0, 0, w, 1))
            .tracks
            .remove(0)
            .cells
            .into_iter()
            .enumerate()
            .map(|(i, c)| (left + i, c.outer))
            .collect()
    }
    fn surround(&self, table: Option<Cell>) -> FlexBox {
        let mut g = FlexBox::new();
        g.decoration = BoxStyle {
            horizontal: Alignment::Center,
            text: Style::new().bg(rgb24(0xffffff)),
            ..Default::default()
        };
        let colors = [0xf368e0, 0xff9f43, 0xee5253, 0x0abde3, 0x10ac84, 0x222f3e];
        let mut table = table;
        let mut index = 0;
        for (r, data) in [
            vec![(5, 5, 1), (2, 5, 2), (5, 5, 4)],
            vec![(1, 5, 5), (10, 5, 6), (1, 5, 5)],
            vec![(1, 5, 4), (1, 4, 3), (1, 3, 2), (1, 4, 1), (1, 5, 0)],
        ]
        .into_iter()
        .enumerate()
        {
            let mut row = Row::new().decorated(BoxStyle {
                horizontal: Alignment::Center,
                text: Style::new().fg(rgb24(0)).add_modifier(Modifier::BOLD),
                ..Default::default()
            });
            for (x, y, i) in data {
                if i == 6 {
                    row.push(table.take().unwrap_or_else(|| Cell::new(x, y)));
                    continue;
                }
                let mut c = Cell::new(x, y)
                    .style(Style::new().bg(rgb24(colors[i])))
                    .align(Alignment::Center, VerticalAlignment::Top);
                if r != 1 {
                    if let Some(s) = self.copies[index].clone() {
                        c = c.generator(move |_, h| {
                            format!("{}{}", "\n".repeat(usize::from(h / 2)), s).into()
                        })
                    }
                    index += 1
                }
                row.push(c)
            }
            g.push(row)
        }
        g
    }
    pub fn grid(&self) -> FlexBox {
        let t = self.clone();
        self.surround(Some(Cell::new(10, 5).widget(move |r, b| t.draw(r, b))))
    }
    pub fn render(&self, area: Rect, b: &mut Buffer) {
        let grid = self.grid();
        let geometry = grid.geometry(area);
        grid.render(area, b);
        for track in geometry.tracks {
            for y in track.content.y..track.content.bottom() {
                for x in track.content.x..track.content.right() {
                    if !track
                        .cells
                        .iter()
                        .any(|cell| cell.visible.contains(Position::new(x, y)))
                    {
                        b[(x, y)].reset();
                    }
                }
                let first = track.cells[0].visible;
                if y < first.bottom() {
                    let pad = (first.x..first.right())
                        .take_while(|x| b[(*x, y)].symbol() == " ")
                        .count();
                    let pad = if pad == usize::from(first.width) {
                        pad / 2
                    } else {
                        pad
                    };
                    for x in first.x..first.x + pad as u16 {
                        b[(x, y)].set_fg(rgb24(0));
                        b[(x, y)].modifier.insert(Modifier::BOLD);
                    }
                }
            }
        }
    }
    fn draw(&self, r: Rect, b: &mut Buffer) {
        if r.is_empty() {
            return;
        }
        let widths = self.widths(r.width);
        let rows = self.visible();
        let h = r.height.saturating_sub(2);
        let (cur, top) = self.position(h as usize);
        for (c, col) in widths {
            let x = r.x + col.x;
            let w = col.width.min(r.right().saturating_sub(x));
            if w == 0 {
                continue;
            }
            let mut mark = String::new();
            if let Some((s, desc)) = self.sort {
                if s == c {
                    mark.push_str(if desc { " ▼" } else { " ▲" })
                }
            }
            let title = self.columns[c];
            if self.filtered_col == c && !self.filter.is_empty() {
                mark.push_str(
                    &" ".repeat(
                        usize::from(w)
                            .saturating_sub(title.width() + mark.width() + 2)
                            .max(1),
                    ),
                );
                mark.push_str("⑂ ")
            }
            if title.width() + mark.width() > w.into()
                && self.sort.is_some_and(|(s, _)| s == c)
                && self.filter.is_empty()
            {
                mark.push(' ')
            }
            let head = format!(
                "{}{}",
                clip(title, usize::from(w).saturating_sub(mark.width()), false),
                mark
            );
            paint(
                b,
                Rect::new(x, r.y, w, 1),
                &head,
                0x7158e2,
                0xffffff,
                false,
                false,
            );
            for pos in 0..h {
                let row = top + usize::from(pos);
                let Some(values) = rows.get(row) else { break };
                let bg = if row == cur {
                    if c == self.col {
                        0xf6e58d
                    } else {
                        0xf7b731
                    }
                } else if row % 2 == 0 {
                    0x3d3d3d
                } else {
                    0x4b4b4b
                };
                paint(
                    b,
                    Rect::new(x, r.y + pos + 1, w, 1),
                    &clip(values[c], w.into(), true),
                    bg,
                    if row == cur { 0 } else { 0xffffff },
                    row == cur,
                    false,
                )
            }
        }
        if r.height > 1 {
            let mut label = format!("{}:{cur}", self.col);
            let full = format!("{label} / {}:{h}", r.width);
            if full.width() <= r.width.into() {
                label = full;
                let filtered = format!("filtered by: {:?} / {label}", self.filter);
                if self.filtered_col == self.col
                    && !self.filter.is_empty()
                    && filtered.width() <= r.width.into()
                {
                    label = filtered
                }
            }
            paint(
                b,
                Rect::new(r.x, r.bottom() - 1, r.width, 1),
                &label,
                0x7158e2,
                0xffffff,
                false,
                true,
            )
        }
    }
}
fn paint(b: &mut Buffer, r: Rect, t: &str, bg: u32, fg: u32, bold: bool, right: bool) {
    let mut s = Style::new().bg(rgb24(bg)).fg(rgb24(fg));
    if bold {
        s = s.add_modifier(Modifier::BOLD)
    }
    for xx in r.x..r.right() {
        b[(xx, r.y)].reset();
        b[(xx, r.y)].set_bg(rgb24(bg));
    }
    let off = if right {
        usize::from(r.width).saturating_sub(t.width())
    } else {
        0
    };
    b.set_stringn(r.x + off as u16, r.y, t, usize::from(r.width) - off, s);
}
fn clip(s: &str, w: usize, ellipsis: bool) -> String {
    if s.width() <= w {
        return s.into();
    }
    if w == 0 {
        return String::new();
    }
    let mut out = String::new();
    for ch in s.chars() {
        if out.width() + unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0)
            > w - usize::from(ellipsis)
        {
            break;
        }
        out.push(ch)
    }
    if ellipsis {
        out.push('…')
    }
    out
}
