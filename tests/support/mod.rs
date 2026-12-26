//! Compare the cells of a rendered Rust frame with the Go reference capture.
use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};
use serde_json::Value;
use unicode_width::UnicodeWidthStr;

#[path = "../../conformance/observation.rs"]
pub mod observation;

pub fn assert_frame(case: &Value, actual: &Buffer) {
    let name = case["case"].as_str().unwrap();
    let width = case["width"].as_u64().unwrap() as u16;
    let height = case["height"].as_u64().unwrap() as u16;
    assert_eq!(
        (actual.area.width, actual.area.height),
        (width, height),
        "{name}"
    );
    let rows = case["frame"].as_array().unwrap();
    assert_eq!(rows.len(), usize::from(height), "{name} frame height");
    for (y, row) in rows.iter().enumerate() {
        let mut x = 0;
        let mut tail_cells = 0;
        for run in row.as_array().unwrap() {
            let symbol = run["s"].as_str().unwrap();
            let w = run["w"].as_u64().unwrap() as usize;
            let style = parse_style(run["sgr"].as_str().unwrap_or_default());
            for _ in 0..run["n"].as_u64().unwrap() {
                let pos = (x, y as u16);
                let cell = &actual[pos];
                if tail_cells == 0 {
                    assert_eq!(cell.symbol(), symbol, "{name} symbol at {pos:?}");
                    assert_eq!(cell.symbol().width(), w, "{name} width at {pos:?}");
                    assert_eq!(
                        (cell.fg, cell.bg, cell.modifier),
                        style,
                        "{name} style at {pos:?}"
                    );
                    tail_cells = w.saturating_sub(1);
                } else {
                    // Ratatui reserves the trailing cell of a wide glyph as a space.
                    assert_eq!((symbol, w), ("", 0), "{name} continuation at {pos:?}");
                    assert_eq!(cell.symbol(), " ", "{name} overlap at {pos:?}");
                    tail_cells -= 1;
                }
                x += 1;
            }
        }
        assert_eq!(x, width, "{name} row {y} width");
    }
    observation::record(case);
}

fn parse_style(sgr: &str) -> (Color, Color, Modifier) {
    let (mut fg, mut bg, mut mods) = (Color::Reset, Color::Reset, Modifier::empty());
    if sgr.is_empty() {
        return (fg, bg, mods);
    }
    let mut codes = sgr
        .strip_prefix("\x1b[")
        .unwrap()
        .strip_suffix('m')
        .unwrap()
        .split(';')
        .map(|x| x.parse::<u8>().unwrap());
    while let Some(code) = codes.next() {
        match code {
            0 => {
                fg = Color::Reset;
                bg = Color::Reset;
                mods = Modifier::empty();
            }
            1 => mods.insert(Modifier::BOLD),
            2 => mods.insert(Modifier::DIM),
            3 => mods.insert(Modifier::ITALIC),
            4 => mods.insert(Modifier::UNDERLINED),
            7 => mods.insert(Modifier::REVERSED),
            9 => mods.insert(Modifier::CROSSED_OUT),
            38 | 48 => {
                let color = match codes.next().unwrap() {
                    2 => Color::Rgb(
                        codes.next().unwrap(),
                        codes.next().unwrap(),
                        codes.next().unwrap(),
                    ),
                    5 => Color::Indexed(codes.next().unwrap()),
                    other => panic!("unknown color mode {other} in {sgr:?}"),
                };
                if code == 38 {
                    fg = color;
                } else {
                    bg = color;
                }
            }
            other => panic!("unknown style {other} in {sgr:?}"),
        }
    }
    (fg, bg, mods)
}
