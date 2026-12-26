use super::grids::*;
use tuiframework::{
    layout::{Alignment, Cell, FlexBox, Row},
    ratatui::{style::Style, text::Text},
    styles::rgb24,
};
const RATIOS: [u16; 20] = [1, 3, 1, 2, 2, 3, 3, 3, 4, 4, 2, 3, 10, 3, 2, 1, 1, 1, 1, 1];
const WIDTHS: [u16; 20] = [
    25, 0, 20, 15, 0, 0, 0, 0, 0, 30, 20, 0, 0, 0, 20, 12, 0, 0, 0, 12,
];
const LABELS: [&str; 20] = [
    "Sidebar",
    "Header Area",
    "Info",
    "Nav",
    "Col1",
    "Main",
    "Col2",
    "Col3",
    "Content",
    "Details",
    "Left",
    "Center",
    "",
    "Dynamic",
    "Right",
    "F1",
    "F2",
    "F3",
    "F4",
    "F5",
];
pub fn mixed(fixed: bool, b: usize, hide: bool) -> FlexBox {
    let mut grid = FlexBox::new();
    let mut i = 0;
    for (r, (count, y, height)) in [(3, 4, 5), (7, 4, 0), (5, 5, 0), (5, 4, 6)]
        .into_iter()
        .enumerate()
    {
        let mut row = Row::new().fixed(if fixed { height } else { 0 });
        for _ in 0..count {
            let idx = i;
            let x = RATIOS[i];
            let width = if fixed { WIDTHS[i] } else { 0 };
            row.push(generator(
                decorated(Cell::new(x, y), i, b).fixed_width(width),
                move |w, h| {
                    if hide {
                        return String::new();
                    }
                    let off = if b == 0 { 0 } else { 2 };
                    let (w, h) = (w + off, h + off);
                    if idx == 12 {
                        return format!(
                            "Mixed Fixed/Dynamic Demo\n{} (b) | Text (h)\n{} (m)\n{}\n{w}x{h}",
                            NAMES[b],
                            if fixed { "Fixed" } else { "Dynamic" },
                            if fixed {
                                "Some cells have fixed W or H"
                            } else {
                                "All cells use ratios [X:Y = X/Tw Y/Th]"
                            }
                        );
                    }
                    let name = if fixed && r == 3 && width > 0 {
                        format!("Fix{}", idx - 14)
                    } else {
                        LABELS[idx].into()
                    };
                    format!(
                        "{name}\nH {}, W {}\n({w}x{h})",
                        if fixed && height > 0 {
                            "fixed"
                        } else {
                            "dynamic"
                        },
                        if width > 0 { "fixed" } else { "dynamic" }
                    )
                },
            ));
            i += 1;
        }
        grid.push(row)
    }
    grid
}
pub fn aligned(a: usize) -> FlexBox {
    let mut grid = FlexBox::new();
    grid.track_alignment = [Alignment::Left, Alignment::Center, Alignment::Right][a];
    let name = ["Left", "Center", "Right"][a];
    let mut i = 0;
    for row in [
        vec![(format!("Row 1: Thick Border\nRow align: {name} (r)"), 4, 0)],
        vec![("Row 2A".into(), 0, 0), ("Row 2B".into(), 0, 0)],
        vec![("Row 3: Normal Border".into(), 2, 0)],
        vec![("Row 4A".into(), 5, 0), ("Row 4B".into(), 5, 0)],
        vec![
            ("R5-1".into(), 0, 0),
            ("R5-2".into(), 0, 0),
            ("R5-3".into(), 0, 0),
        ],
        vec![(
            "Row 6: Rounded Border\nPress (r) to cycle alignment".into(),
            3,
            140,
        )],
        vec![("Row 7: Solid Fill".into(), 0, 140)],
    ] {
        let mut track = Row::new();
        for (label, b, width) in row {
            let off = if b == 0 { 0 } else { 2 };
            track.push(generator(
                decorated(Cell::new(1, 1), i % 10, b).fixed_width(width),
                move |w, h| format!("{label}\n{}x{}", w + off, h + off),
            ));
            i += 1
        }
        grid.push(track)
    }
    grid
}
const LETTERS: &[u8] = b"CDEFGIJKLMNOPQRSTUVW";
#[derive(Clone)]
pub struct Editor {
    fixed: [[bool; 2]; 20],
    values: [[u16; 4]; 20],
    index: Option<usize>,
    field: Option<usize>,
    input: String,
    first: bool,
}
impl Default for Editor {
    fn default() -> Self {
        let mut values = [[20, 5, 1, 4]; 20];
        for (i, v) in values.iter_mut().enumerate() {
            v[2] = RATIOS[i];
            v[3] = if i < 3 {
                3
            } else if (10..15).contains(&i) {
                5
            } else {
                4
            }
        }
        Self {
            fixed: [[false; 2]; 20],
            values,
            index: None,
            field: None,
            input: String::new(),
            first: false,
        }
    }
}
impl Editor {
    pub fn key(&mut self, key: &str) -> bool {
        if let Some(i) = self.index {
            if let Some(f) = self.field {
                match key {
                    "esc" => self.field = None,
                    "enter" => {
                        if let Ok(n) = self.input.parse::<u16>() {
                            if n > 0 {
                                self.values[i][f] = n
                            }
                        }
                        self.field = None
                    }
                    "backspace" => {
                        self.input.pop();
                        self.first = false
                    }
                    k if k.len() == 1 && k.as_bytes()[0].is_ascii_digit() => {
                        if self.first {
                            self.input.clear();
                            self.first = false
                        }
                        self.input.push_str(k)
                    }
                    _ => {}
                }
            } else {
                match key {
                    "esc" => self.index = None,
                    "w" | "h" => {
                        let n = usize::from(key == "h");
                        self.fixed[i][n] = !self.fixed[i][n];
                        self.field = Some(if self.fixed[i][n] { n } else { n + 2 })
                    }
                    "1" if self.fixed[i][0] => self.field = Some(0),
                    "2" if self.fixed[i][1] => self.field = Some(1),
                    "3" if !self.fixed[i][0] => self.field = Some(2),
                    "4" if !self.fixed[i][1] => self.field = Some(3),
                    _ => {}
                }
                if let Some(f) = self.field {
                    self.input = self.values[i][f].to_string();
                    self.first = true
                }
            }
            true
        } else if matches!(key, "q" | "Q") {
            false
        } else if let [letter] = key.as_bytes() {
            self.index = LETTERS
                .iter()
                .position(|&l| l == letter.to_ascii_uppercase());
            self.index.is_some()
        } else {
            false
        }
    }
    pub fn status(&self, b: usize) -> String {
        if let Some(i) = self.index {
            let l = LETTERS[i] as char;
            if let Some(f) = self.field {
                return format!(
                    "Setting {} for [{l}]: {} | (Enter) confirm (ESC) cancel",
                    ["width", "height", "ratioX", "ratioY"][f],
                    self.input
                );
            }
            return format!(
                "[{l}] W:{} H:{} | (w) width (h) height (ESC) exit",
                self.fixed[i][0], self.fixed[i][1]
            );
        }
        format!(
            "{} (b) | Text (h) | Select cell (C-W, skip H) | About (a)",
            NAMES[b]
        )
    }
    pub fn grid(&self, b: usize, hide: bool) -> FlexBox {
        let mut grid = FlexBox::new();
        let mut i = 0;
        for count in [3, 7, 5, 5] {
            let mut row = Row::new();
            for _ in 0..count {
                let l = LETTERS[i] as char;
                let v = self.values[i];
                let fixed = self.fixed[i];
                let modes = [0, 1].map(|j| {
                    if fixed[j] {
                        format!("fix({})", v[j])
                    } else {
                        format!("dyn(×{})", v[j + 2])
                    }
                });
                let menu = self.index == Some(i);
                let field = self.field;
                let input = self.input.clone();
                let formodes = [0, 1].map(|j| {
                    if fixed[j] {
                        format!("Fixed ({})", v[j])
                    } else {
                        format!("Dynamic (×{})", v[j + 2])
                    }
                });
                let c = Cell::new(v[2], v[3])
                    .fixed_width(if fixed[0] { v[0] } else { 0 })
                    .fixed_height(if fixed[1] { v[1] } else { 0 });
                let configured = decorated(c, i, b).generator(move |w, h| {
                    if menu {
                        let (text, foreground) = match field {
                            Some(f) => {
                                let label = ["Fixed Width", "Fixed Height", "Width Ratio", "Height Ratio"][f];
                                (format!("[{l}] SETTING\n\n{label}:\n{input}_\n\n[ENTER] accept\n[0-9] type new value\n[ESC] cancel"),0x00ff00)
                            }
                            None => (
                                format!("[{l}] CONFIG\n\nWidth:  {}\nHeight: {}\n\n[w] toggle & set width\n[h] toggle & set height\n\n[ESC] to exit", formodes[0], formodes[1]),
                                0xffffff,
                            ),
                        };
                        let text = Text::styled(text, Style::new().fg(rgb24(foreground)));
                        return centered(text, w, h).style(Style::new().bg(rgb24(0x1a1a1a)));
                    }
                    if hide { return Text::default(); }
                    let border_width = if b == 0 { 0 } else { 2 };
                    centered(format!("[{l}]\nW:{}\nH:{}\nActual:{}x{}", modes[0], modes[1], w + border_width, h + border_width), w, h)
                });
                row.push(configured);
                i += 1
            }
            grid.push(row)
        }
        grid
    }
}
