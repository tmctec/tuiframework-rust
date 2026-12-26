//! Grapheme-aware composition of styled terminal lines.
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};
use std::{fmt, fmt::Write};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Paint {
    pub foreground: Color,
    pub background: Color,
    pub attributes: Modifier,
    pub underline: u8,
    pub underline_color: Color,
    pub hyperlink: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    pub symbol: String,
    pub width: u16,
    pub paint: Paint,
}
impl Cell {
    fn blank(background: Color) -> Self {
        Self {
            symbol: " ".into(),
            width: 1,
            paint: Paint {
                background,
                ..Default::default()
            },
        }
    }
    pub fn has_background(&self) -> bool {
        self.paint.background != Color::Reset
    }
}
impl Paint {
    pub(super) fn style(&self) -> Style {
        let mut style = Style::new()
            .fg(self.foreground)
            .bg(self.background)
            .underline_color(self.underline_color)
            .add_modifier(self.attributes);
        if self.underline > 0 {
            style = style.add_modifier(Modifier::UNDERLINED);
        }
        style
    }
    fn color(&mut self, key: u16, color: Color) {
        match key {
            38 => self.foreground = color,
            48 => self.background = color,
            _ => self.underline_color = color,
        }
    }
    fn clear(&mut self) {
        let link = std::mem::take(&mut self.hyperlink);
        *self = Self {
            hyperlink: link,
            ..Default::default()
        };
    }
    fn sgr(&mut self, params: &str) {
        use Modifier as M;
        let mut codes = params.split(';');
        while let Some(code) = codes.next() {
            if code.contains(':') {
                let mut fields = code.split(':');
                match fields.next() {
                    Some("4") => {
                        if let Some(n) = fields
                            .next()
                            .and_then(|v| v.parse::<u8>().ok())
                            .filter(|&n| n <= 5)
                        {
                            self.underline = n
                        }
                    }
                    Some(k @ ("38" | "48" | "58")) => {
                        let mut parts = fields.filter(|v| !v.is_empty()).collect::<Vec<_>>();
                        if parts.len() == 5 && parts[0] == "2" {
                            parts.remove(1);
                        }
                        if let Some(c) = extended(&mut parts.into_iter()) {
                            self.color(k.parse().unwrap(), c)
                        }
                    }
                    _ => {}
                }
                continue;
            }
            let Ok(n) = code
                .parse::<u16>()
                .or_else(|e| if code.is_empty() { Ok(0) } else { Err(e) })
            else {
                continue;
            };
            match n {
                0 => self.clear(),
                1 => self.attributes.insert(M::BOLD),
                2 => self.attributes.insert(M::DIM),
                3 => self.attributes.insert(M::ITALIC),
                4 => self.underline = 1,
                5 | 6 => self.attributes.insert(M::SLOW_BLINK),
                7 => self.attributes.insert(M::REVERSED),
                8 => self.attributes.insert(M::HIDDEN),
                9 => self.attributes.insert(M::CROSSED_OUT),
                21 => self.underline = 2,
                22 => self.attributes.remove(M::BOLD | M::DIM),
                23 => self.attributes.remove(M::ITALIC),
                24 => self.underline = 0,
                25 => self.attributes.remove(M::SLOW_BLINK | M::RAPID_BLINK),
                27 => self.attributes.remove(M::REVERSED),
                28 => self.attributes.remove(M::HIDDEN),
                29 => self.attributes.remove(M::CROSSED_OUT),
                30..=37 => self.foreground = basic((n - 30) as u8),
                90..=97 => self.foreground = basic((n - 90 + 8) as u8),
                40..=47 => self.background = basic((n - 40) as u8),
                100..=107 => self.background = basic((n - 100 + 8) as u8),
                38 | 48 | 58 => {
                    if let Some(c) = extended(&mut codes) {
                        self.color(n, c)
                    } else {
                        break;
                    }
                }
                39 => self.foreground = Color::Reset,
                49 => self.background = Color::Reset,
                59 => self.underline_color = Color::Reset,
                _ => {}
            }
        }
    }
}
const ANSI: [Color; 16] = [
    Color::Black,
    Color::Red,
    Color::Green,
    Color::Yellow,
    Color::Blue,
    Color::Magenta,
    Color::Cyan,
    Color::Gray,
    Color::DarkGray,
    Color::LightRed,
    Color::LightGreen,
    Color::LightYellow,
    Color::LightBlue,
    Color::LightMagenta,
    Color::LightCyan,
    Color::White,
];
fn basic(index: u8) -> Color {
    ANSI[index as usize]
}
fn extended<'a>(codes: &mut impl Iterator<Item = &'a str>) -> Option<Color> {
    match codes.next()? {
        "5" => Some(Color::Indexed(codes.next()?.parse().ok()?)),
        "2" => Some(Color::Rgb(
            codes.next()?.parse().ok()?,
            codes.next()?.parse().ok()?,
            codes.next()?.parse().ok()?,
        )),
        _ => None,
    }
}
/// Count display cells with the terminal's ambiguous-width preference.
pub fn display_width(s: &str) -> usize {
    match std::env::var("RUNEWIDTH_EASTASIAN").as_deref() {
        Ok("1" | "true" | "TRUE" | "True" | "t" | "T") => s.width_cjk(),
        _ => s.width(),
    }
}
pub(super) fn atoms(mut line: &str) -> Vec<Cell> {
    let mut result: Vec<Cell> = Vec::new();
    let mut paint = Paint::default();
    while !line.is_empty() {
        if let Some(control) = line.strip_prefix('\x1b') {
            let bytes = control.as_bytes();
            let length = match bytes.first() {
                Some(b'[') => {
                    let end = bytes
                        .iter()
                        .enumerate()
                        .skip(1)
                        .find(|(_, b)| (0x40..=0x7e).contains(*b))
                        .map(|(n, _)| n);
                    if let Some(end) = end {
                        if bytes[end] == b'm' {
                            paint.sgr(&control[1..end]);
                        }
                        end + 1
                    } else {
                        control.len()
                    }
                }
                Some(b']' | b'P' | b'_' | b'^' | b'X') => {
                    let bell = control.find('\x07').map(|i| (i, 1));
                    let st = control.find("\x1b\\").map(|i| (i, 2));
                    let (end, consumed) = bell
                        .into_iter()
                        .chain(st)
                        .min()
                        .unwrap_or((control.len(), 0));
                    if let Some(link) = control[..end].strip_prefix("]8;") {
                        paint.hyperlink =
                            if link.split_once(';').is_some_and(|(_, url)| !url.is_empty()) {
                                link.into()
                            } else {
                                String::new()
                            };
                    }
                    end + consumed
                }
                _ => bytes
                    .iter()
                    .position(|&b| (0x30..=0x7e).contains(&b))
                    .map_or(control.len(), |i| i + 1),
            };
            line = &control[length..];
            continue;
        }
        let next = line.find('\x1b').unwrap_or(line.len());
        for symbol in line[..next].graphemes(true) {
            if symbol.chars().any(char::is_control) {
                continue;
            }
            let width = display_width(symbol) as u16;
            if width == 0 {
                if let Some(last) = result.last_mut() {
                    last.symbol.push_str(symbol);
                }
                continue;
            }
            result.push(Cell {
                symbol: symbol.into(),
                width,
                paint: paint.clone(),
            });
        }
        line = &line[next..];
    }
    result
}
fn fill(line: &str, row: &mut [Cell], bg: Color) {
    let blank = Cell::blank(bg);
    row.fill(blank);
    let mut x = 0;
    for mut c in atoms(line) {
        let w = usize::from(c.width);
        if x + w > row.len() {
            break;
        }
        if !c.has_background() {
            c.paint.background = bg;
        }
        for tail in &mut row[x + 1..x + w] {
            *tail = Cell {
                symbol: String::new(),
                width: 0,
                paint: c.paint.clone(),
            };
        }
        row[x] = c;
        x += w;
    }
}
pub fn parse_cells(line: &str, width: usize) -> Vec<Cell> {
    let mut row = vec![Cell::blank(Color::Reset); width];
    fill(line, &mut row, Color::Reset);
    row
}
pub fn get_lines(text: &str) -> (Vec<&str>, usize) {
    let lines = text.split('\n').collect::<Vec<_>>();
    let width = lines
        .iter()
        .map(|line| atoms(line).iter().map(|c| usize::from(c.width)).sum())
        .max()
        .unwrap_or(0);
    (lines, width)
}
fn color_sgr(key: u8, color: Color) -> Option<String> {
    match color {
        Color::Reset => None,
        Color::Rgb(r, g, b) => Some(format!("{key};2;{r};{g};{b}")),
        Color::Indexed(i) => Some(format!("{key};5;{i}")),
        other => {
            let index = ANSI.iter().position(|&c| c == other)? as u8;
            if key == 58 {
                return Some(format!("58;5;{index}"));
            }
            Some(
                ((if key == 38 { 30 } else { 40 }) + if index < 8 { index } else { index + 52 })
                    .to_string(),
            )
        }
    }
}
fn paint_sequence(out: &mut String, p: &Paint) {
    let mut codes = Vec::new();
    for (m, n) in [
        (Modifier::BOLD, 1),
        (Modifier::DIM, 2),
        (Modifier::ITALIC, 3),
        (Modifier::SLOW_BLINK, 5),
        (Modifier::REVERSED, 7),
        (Modifier::HIDDEN, 8),
        (Modifier::CROSSED_OUT, 9),
    ] {
        if p.attributes.contains(m) {
            codes.push(n.to_string());
        }
    }
    if p.underline > 0 {
        codes.push(format!("4:{}", p.underline));
    }
    codes.extend(
        [
            (38, p.foreground),
            (48, p.background),
            (58, p.underline_color),
        ]
        .into_iter()
        .filter_map(|(k, c)| color_sgr(k, c)),
    );
    if !codes.is_empty() {
        let _ = write!(out, "\x1b[{}m", codes.join(";"));
    }
}
pub fn render_cells(row: &[Cell]) -> String {
    let mut out = String::new();
    let mut last = Paint::default();
    for c in row.iter().filter(|c| c.width != 0) {
        if c.paint != last {
            if last.hyperlink != c.paint.hyperlink {
                if !last.hyperlink.is_empty() {
                    out.push_str("\x1b]8;;\x1b\\");
                }
                if !c.paint.hyperlink.is_empty() {
                    let _ = write!(out, "\x1b]8;{}\x1b\\", c.paint.hyperlink);
                }
            }
            if last != Paint::default() {
                out.push_str("\x1b[0m");
            }
            paint_sequence(&mut out, &c.paint);
            last.clone_from(&c.paint);
        }
        out.push_str(&c.symbol);
    }
    if !last.hyperlink.is_empty() {
        out.push_str("\x1b]8;;\x1b\\");
    }
    if last != Paint::default() {
        out.push_str("\x1b[0m");
    }
    out
}
pub fn fill_background(lines: &[impl AsRef<str>], width: usize, bg: Color) -> Vec<String> {
    let mut row = vec![Cell::blank(bg); width];
    lines
        .iter()
        .map(|line| {
            fill(line.as_ref(), &mut row, bg);
            render_cells(&row)
        })
        .collect()
}
#[derive(Default)]
pub struct Canvas {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}
impl Canvas {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn width(&self) -> u16 {
        self.width
    }
    pub fn height(&self) -> u16 {
        self.height
    }
    pub fn reset(&mut self, width: u16, height: u16, bg: Color) -> &mut Self {
        self.width = width;
        self.height = height;
        self.cells
            .resize(usize::from(width) * usize::from(height), Cell::blank(bg));
        self.cells.fill(Cell::blank(bg));
        self
    }
    pub fn draw(
        &mut self,
        lines: &[impl AsRef<str>],
        x: i32,
        y: i32,
        width: u16,
        height: u16,
        bg: Color,
    ) -> &mut Self {
        let x = x.max(0) as usize;
        let y = y.max(0) as usize;
        let stride = usize::from(self.width);
        let end = (x + usize::from(width)).min(stride);
        if x >= end {
            return self;
        }
        for (i, yy) in (y..(y + usize::from(height)).min(usize::from(self.height))).enumerate() {
            let row = &mut self.cells[yy * stride..(yy + 1) * stride];
            if x > 0 && row[x].width == 0 {
                row[x - 1].symbol = " ".into();
                row[x - 1].width = 1;
            }
            if end < stride && row[end].width == 0 {
                row[end].symbol = " ".into();
                row[end].width = 1;
            }
            fill(
                lines.get(i).map_or("", |l| l.as_ref()),
                &mut row[x..end],
                bg,
            );
        }
        self
    }
    pub fn render(&self, area: Rect, buffer: &mut Buffer) {
        for y in 0..self.height.min(area.height) {
            for x in 0..self.width.min(area.width) {
                let src = &self.cells[usize::from(y) * usize::from(self.width) + usize::from(x)];
                if let Some(cell) = buffer.cell_mut((area.x + x, area.y + y)) {
                    cell.reset();
                    cell.set_symbol(
                        if src.width == 0 || x.saturating_add(src.width) > area.width {
                            " "
                        } else {
                            &src.symbol
                        },
                    )
                    .set_style(src.paint.style());
                }
            }
        }
    }
}
impl fmt::Display for Canvas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..usize::from(self.height) {
            if y > 0 {
                f.write_str("\n")?;
            }
            let stride = usize::from(self.width);
            f.write_str(&render_cells(&self.cells[y * stride..(y + 1) * stride]))?;
        }
        Ok(())
    }
}
