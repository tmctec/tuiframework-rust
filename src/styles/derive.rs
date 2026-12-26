//! Color measurement, CIELAB interpolation, and readable three-color themes.
use super::{rgb24, Border, Palette};
use ratatui::style::Color;
use std::{error::Error, fmt};

fn channels(color: Color) -> [u8; 3] {
    use Color::*;
    let index = match color {
        Rgb(r, g, b) => return [r, g, b],
        Reset | Black => 0,
        Red => 1,
        Green => 2,
        Yellow => 3,
        Blue => 4,
        Magenta => 5,
        Cyan => 6,
        Gray => 7,
        DarkGray => 8,
        LightRed => 9,
        LightGreen => 10,
        LightYellow => 11,
        LightBlue => 12,
        LightMagenta => 13,
        LightCyan => 14,
        White => 15,
        Indexed(i) => i,
    };
    match index {
        0..=15 => {
            let table = [
                0, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xc0c0c0, 0x808080,
                0xff0000, 0x00ff00, 0xffff00, 0x0000ff, 0xff00ff, 0x00ffff, 0xffffff,
            ];
            channels(rgb24(table[index as usize]))
        }
        16..=231 => {
            let i = index - 16;
            let levels = [0, 95, 135, 175, 215, 255];
            [i / 36, i / 6 % 6, i % 6].map(|n| levels[n as usize])
        }
        _ => [8 + (index - 232) * 10; 3],
    }
}
pub fn hex(color: Color) -> String {
    if color == Color::Reset {
        return String::new();
    }
    let [r, g, b] = channels(color);
    format!("#{r:02x}{g:02x}{b:02x}")
}
fn linear(v: f64, cutoff: f64) -> f64 {
    if v <= cutoff {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
fn luminance(c: Color) -> f64 {
    let [r, g, b] = channels(c).map(|n| linear(f64::from(n) / 255.0, 0.03928));
    0.2126 * r + 0.7152 * g + 0.0722 * b
}
pub fn contrast(a: Color, b: Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
pub fn is_dark(c: Color) -> bool {
    let v = channels(c);
    u16::from(*v.iter().max().unwrap()) + u16::from(*v.iter().min().unwrap()) < 255
}
fn lab_channels(c: Color) -> [f64; 3] {
    let [r, g, b] = channels(c).map(|n| linear(f64::from(n) / 255.0, 0.04045));
    let x = (0.4123907993 * r + 0.3575843394 * g + 0.1804807884 * b) / 0.95047;
    let y = 0.2126390059 * r + 0.7151686788 * g + 0.0721923154 * b;
    let z = (0.0193308187 * r + 0.1191947798 * g + 0.9505321522 * b) / 1.08883;
    [x, y, z].map(|n| {
        if n > (6.0_f64 / 29.).powi(3) {
            n.cbrt()
        } else {
            n * (29.0_f64 / 6.).powi(2) / 3. + 4. / 29.
        }
    })
}
/// Interpolate using D65 CIELAB and return an eight-bit sRGB terminal color.
pub fn blend(from: Color, to: Color, fraction: f64) -> Color {
    let a = lab_channels(from);
    let b = lab_channels(to);
    let t = fraction.clamp(0., 1.);
    let [x, y, z] = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t).map(|v| {
        if v > 6. / 29. {
            v.powi(3)
        } else {
            3. * (6.0_f64 / 29.).powi(2) * (v - 4. / 29.)
        }
    });
    let x = x * 0.95047;
    let z = z * 1.08883;
    let [r, g, b] = [
        3.2409699419 * x - 1.5373831776 * y - 0.4986107603 * z,
        -0.9692436363 * x + 1.8759675015 * y + 0.0415550574 * z,
        0.0556300797 * x - 0.2039769589 * y + 1.0569715142 * z,
    ]
    .map(|v| {
        let s = if v <= 0.0031308 {
            v * 12.92
        } else {
            1.055 * v.powf(1. / 2.4) - 0.055
        };
        ((s.clamp(0., 1.) * 65535. + 0.5) as u16 >> 8) as u8
    });
    Color::Rgb(r, g, b)
}
fn shade(c: Color, amount: f64) -> Color {
    let [r, g, b] = channels(c).map(|n| {
        let n = f64::from(n);
        if amount < 0. {
            (n * (1. + amount)) as u8
        } else {
            (n + 255. * amount).min(255.) as u8
        }
    });
    Color::Rgb(r, g, b)
}
#[derive(Debug, Clone, PartialEq)]
pub enum LowContrast {
    Unset,
    Text(f64),
    Accent(f64),
}
impl fmt::Display for LowContrast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("styles: colors are too close to read: ")?;
        match self {
            Self::Unset => f.write_str("the background, text and accent must all be set"),
            Self::Text(c) => write!(f, "text on background is {c:.1}:1, want at least 4.5:1"),
            Self::Accent(c) => write!(f, "accent on background is {c:.1}:1, want at least 3.0:1"),
        }
    }
}
impl Error for LowContrast {}
pub fn palette_from(bg: Color, fg: Color, accent: Color) -> Result<Palette, LowContrast> {
    if [bg, fg, accent].contains(&Color::Reset) {
        return Err(LowContrast::Unset);
    }
    let body = contrast(bg, fg);
    if body < 4.5 {
        return Err(LowContrast::Text(body));
    }
    let highlight = contrast(bg, accent);
    if highlight < 3. {
        return Err(LowContrast::Accent(highlight));
    }
    let dark = is_dark(bg);
    let pick = |light, night| rgb24(if dark { night } else { light });
    let direction = if dark { 1. } else { -1. };
    let ramp = |step: u8| blend(bg, fg, f64::from(step) / 12.);
    let mut p = Palette {
        name: "Custom".into(),
        border: Border::Rounded,
        bg0: bg,
        bg1: ramp(1),
        bg2: ramp(2),
        bg3: ramp(4),
        fg0: shade(fg, direction * 0.08),
        fg1: fg,
        fg2: ramp(10),
        fg3: ramp(8),
        gray: ramp(6),
        red: pick(0xd20f39, 0xf7768e),
        orange: pick(0xc2570c, 0xff9e64),
        green: pick(0x2f7d32, 0x9ece6a),
        yellow: pick(0x9a6700, 0xe0af68),
        blue: pick(0x1e66f5, 0x7aa2f7),
        purple: accent,
        pink: pick(0xc2338f, 0xf5a9d0),
        aqua: pick(0x0b7c93, 0x7dcfff),
        hero: accent,
        hero_dk: shade(accent, -direction * 0.25),
        ..Default::default()
    };
    for (base, light, dark) in [
        (p.gray, &mut p.gray_lt, &mut p.gray_dk),
        (p.red, &mut p.red_lt, &mut p.red_dk),
        (p.orange, &mut p.orange_lt, &mut p.orange_dk),
        (p.green, &mut p.green_lt, &mut p.green_dk),
        (p.yellow, &mut p.yellow_lt, &mut p.yellow_dk),
        (p.blue, &mut p.blue_lt, &mut p.blue_dk),
        (p.purple, &mut p.purple_lt, &mut p.purple_dk),
        (p.pink, &mut p.pink_lt, &mut p.pink_dk),
        (p.aqua, &mut p.aqua_lt, &mut p.aqua_dk),
    ] {
        *light = shade(base, 0.15);
        *dark = shade(base, -0.2);
    }
    Ok(p)
}
pub fn must_palette_from(bg: Color, fg: Color, accent: Color) -> Palette {
    palette_from(bg, fg, accent).unwrap_or_else(|e| panic!("{e}"))
}
