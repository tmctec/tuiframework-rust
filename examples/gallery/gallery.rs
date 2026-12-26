#[path = "about.rs"]
mod about;
#[path = "grids.rs"]
mod grids;
#[path = "settings.rs"]
mod settings;
#[path = "table.rs"]
mod table;
use std::time::Duration;
use tuiframework::{
    crossterm::event::{Event, KeyEventKind, MouseButton, MouseEventKind},
    layout::{Border, BorderType, BoxStyle, Cell, FlexBox, Padding, Position, Rect, Row},
    ratatui::{
        buffer::Buffer,
        style::{Modifier, Style},
        widgets::{Paragraph, Widget},
    },
    styles::rgb24,
    tabapp::{Command, MouseMode},
    terminal::{key_name, Application, Settings},
};
use unicode_width::UnicodeWidthStr;

pub const DEMOS: [(u8, &str); 11] = [
    (1, "FlexBox Simple"),
    (2, "FlexBox Horizontal"),
    (3, "FlexBox with Table"),
    (6, "Nested Borders"),
    (7, "Simple Borders"),
    (8, "Fixed Row Heights"),
    (9, "Fixed Column Widths"),
    (10, "Mixed Fixed/Dynamic"),
    (11, "Cell Config"),
    (12, "Row Alignment"),
    (13, "Mouse and Cursor"),
];
pub struct Gallery {
    demos: Vec<Demo>,
    index: usize,
    browse: bool,
    splash: bool,
    area: Rect,
}
impl Gallery {
    pub fn new(number: Option<u8>) -> Result<Self, String> {
        let index = match number {
            Some(n) => DEMOS
                .iter()
                .position(|(id, _)| *id == n)
                .ok_or_else(|| format!("unknown flexbox example {n}"))?,
            None => 0,
        };
        Ok(Self {
            demos: DEMOS.iter().map(|(n, _)| Demo::new(*n)).collect(),
            index,
            browse: number.is_none(),
            splash: number.is_none(),
            area: Rect::default(),
        })
    }
    fn content(&self, area: Rect) -> Rect {
        let skip = u16::from(self.browse && !self.splash).min(area.height);
        Rect::new(area.x, area.y + skip, area.width, area.height - skip)
    }
    pub fn cursor(&self) -> Option<Position> {
        let d = &self.demos[self.index];
        if self.splash || d.number != 13 || d.about {
            return None;
        }
        let area = self.content(self.area);
        let b = d.grid(area).geometry(area);
        b.tracks
            .iter()
            .flat_map(|r| r.cells.iter())
            .nth(d.selected)
            .map(|c| c.content)
            .filter(|r| !r.is_empty())
            .map(|r| Position::new(r.x, r.y))
    }
}
impl Application for Gallery {
    fn settings(&self) -> Settings {
        let n = self.demos[self.index].number;
        Settings {
            title: if self.splash {
                "Stickers demos".into()
            } else {
                format!("Stickers: {}", DEMOS[self.index].1)
            },
            mouse: if !self.splash && matches!(n, 3 | 13) {
                MouseMode::CellMotion
            } else {
                MouseMode::None
            },
            ..Default::default()
        }
    }
    fn render(&mut self, area: Rect, b: &mut Buffer) {
        self.area = area;
        if self.splash {
            let names = DEMOS
                .iter()
                .map(|(n, name)| format!("{n}: {name}"))
                .collect::<Vec<_>>()
                .join("\n");
            Paragraph::new(format!(
                "Stickers demos\n\n{names}\n\nPress any key to start • q to quit"
            ))
            .render(area, b);
            return;
        }
        if self.browse {
            let (n, name) = DEMOS[self.index];
            b.set_stringn(
                area.x,
                area.y,
                format!("{n}: {name}   [Tab] next  [Shift+Tab] previous  [a] about  [q] quit"),
                area.width.into(),
                Style::new().add_modifier(Modifier::BOLD),
            );
        }
        let r = self.content(area);
        if !r.is_empty() {
            self.demos[self.index].draw(r, b)
        }
    }
    fn cursor(&self) -> Option<Position> {
        Gallery::cursor(self)
    }
    fn on_event(&mut self, e: Event, _now: Duration) -> Vec<Command> {
        let area = self.content(self.area);
        let d = &mut self.demos[self.index];
        match e {
            Event::Resize(w, h) => self.area = Rect::new(0, 0, w, h),
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                let key = key_name(k);
                if key == "ctrl+c" || (key == "q" && self.browse) {
                    return vec![Command::Quit];
                }
                if self.splash {
                    self.splash = false;
                    return vec![];
                }
                if self.browse && matches!(key.as_str(), "tab" | "shift+tab") {
                    self.index = if key == "tab" {
                        (self.index + 1) % DEMOS.len()
                    } else {
                        (self.index + DEMOS.len() - 1) % DEMOS.len()
                    }
                } else if d.key(&key, area) {
                    return vec![Command::Quit];
                }
            }
            Event::Mouse(m) if !self.splash => {
                if d.number == 3 {
                    match m.kind {
                        MouseEventKind::Down(MouseButton::Left) => {
                            d.table.click(area, m.column, m.row)
                        }
                        MouseEventKind::ScrollDown => d.table.key("down", area),
                        MouseEventKind::ScrollUp => d.table.key("up", area),
                        _ => {}
                    }
                }
                if d.number == 13 && m.kind == MouseEventKind::Down(MouseButton::Left) {
                    let g = d.grid(area);
                    if let Some(index) = g
                        .cell_at(area, Position::new(m.column, m.row))
                        .and_then(|c| c.id.parse().ok())
                    {
                        d.selected = index;
                    }
                }
            }
            Event::Paste(s) if d.number == 3 && !self.splash => d.table.paste(&s),
            _ => {}
        }
        vec![]
    }
}
struct Demo {
    number: u8,
    border: usize,
    fixed: bool,
    hide: bool,
    about: bool,
    align: usize,
    selected: usize,
    editor: settings::Editor,
    table: table::Table,
}
impl Demo {
    fn new(number: u8) -> Self {
        Self {
            number,
            border: if number == 6 { 3 } else { 2 },
            fixed: true,
            hide: false,
            about: false,
            align: 0,
            selected: 0,
            editor: Default::default(),
            table: Default::default(),
        }
    }
    fn key(&mut self, key: &str, area: Rect) -> bool {
        if self.number == 11 && self.editor.key(key) {
            return false;
        }
        match key {
            "q" | "Q" | "ctrl+c" => return true,
            "a" => self.about = !self.about,
            "m" if matches!(self.number, 8..=10) => self.fixed = !self.fixed,
            "b" if self.number == 6 => self.border = 2 + (self.border - 1) % 4,
            "b" if self.number == 7 => self.border = (self.border + 1) % 6,
            "b" | "B" if matches!(self.number, 10 | 11) => {
                self.border = match self.border {
                    0 => 2,
                    5 => 0,
                    n => n + 1,
                }
            }
            "h" | "H" if matches!(self.number, 10 | 11) => self.hide = !self.hide,
            "r" if self.number == 12 => self.align = (self.align + 1) % 3,
            "right" | "down" if self.number == 13 => self.selected = (self.selected + 1) % 9,
            "left" | "up" if self.number == 13 => self.selected = (self.selected + 8) % 9,
            _ if self.number == 3 => self.table.key(key, area),
            _ => {}
        }
        false
    }
    fn grid(&self, area: Rect) -> FlexBox {
        match self.number {
            1 | 2 | 7 => grids::ratio_grid(self.number, self.border),
            3 => self.table.grid(),
            6 => grids::nested(area, self.border, 0),
            8 => grids::fixed_rows(self.fixed),
            9 => grids::fixed_width(self.fixed, area),
            10 => settings::mixed(self.fixed, self.border, self.hide),
            11 => self.editor.grid(self.border, self.hide),
            12 => settings::aligned(self.align),
            13 => grids::mouse_grid(area, self.selected),
            _ => unreachable!("validated demo number"),
        }
    }
    fn draw(&self, area: Rect, buf: &mut Buffer) {
        let mut body = area;
        if self.number == 11 {
            buf.set_stringn(
                body.x,
                body.y,
                self.editor.status(self.border),
                body.width.into(),
                Style::new().add_modifier(Modifier::BOLD),
            );
            body.y += 1;
            body.height -= 1;
        }
        if self.number == 3 {
            self.table.render(body, buf)
        } else {
            self.grid(body).render(body, buf)
        }
        if self.about {
            let text = about::text(self.number);
            let w = text.lines().map(UnicodeWidthStr::width).max().unwrap_or(0) as u16 + 10;
            let h = text.lines().count() as u16 + 6;
            let full = Rect::new(0, 0, w, h);
            let mut overlay = Buffer::empty(full);
            let c = Cell::new(1, 1).text(text).decorated(BoxStyle {
                padding: Padding::new(4, 4, 2, 2),
                border: Some(Border::new(
                    BorderType::Rounded,
                    Style::new().fg(rgb24(0x874bfd)),
                )),
                text: Style::new().bg(rgb24(0x1a1a2e)),
                ..Default::default()
            });
            FlexBox::new()
                .track(Row::new().cell(c))
                .render(full, &mut overlay);
            let left = (i32::from(area.width) - i32::from(w)) / 2;
            let top = (i32::from(area.height) - i32::from(h)) / 2;
            for y in 0..area.height {
                for x in 0..area.width {
                    let (sx, sy) = (i32::from(x) - left, i32::from(y) - top);
                    if (0..i32::from(w)).contains(&sx) && (0..i32::from(h)).contains(&sy) {
                        buf[(area.x + x, area.y + y)] = overlay[(sx as u16, sy as u16)].clone()
                    }
                }
            }
        }
    }
}
