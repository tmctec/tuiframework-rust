use tuiframework::{
    layout::{
        place_text, Alignment, Border, BorderType, Cell, FlexBox, Rect, Row, VerticalAlignment,
    },
    ratatui::{
        style::{Color, Modifier, Style},
        text::Text,
    },
    styles::rgb24,
};
pub const COLORS: [u32; 20] = [
    0xfc5c65, 0xfd9644, 0xfed330, 0x26de81, 0x2bcbba, 0xeb3b5a, 0xfa8231, 0xf7b731, 0x20bf6b,
    0x0fb9b1, 0x45aaf2, 0x4b7bec, 0xa55eea, 0xd1d8e0, 0x778ca3, 0x2d98da, 0x3867d6, 0x8854d0,
    0xa5b1c2, 0x4b6584,
];
const BORDERS: [BorderType; 4] = [
    BorderType::Plain,
    BorderType::Rounded,
    BorderType::Thick,
    BorderType::Double,
];
pub const NAMES: [&str; 6] = [
    "Filled Background",
    "Hidden Border",
    "Normal Border",
    "Rounded Border",
    "Thick Border",
    "Double Border",
];
pub fn decorated(mut c: Cell, idx: usize, b: usize) -> Cell {
    let color = rgb24(COLORS[idx % COLORS.len()]);
    if b == 0 {
        return c.style(Style::new().bg(color));
    }
    let mut line = if b == 1 {
        Border::hidden()
    } else {
        Border::new(BORDERS[b - 2], Style::new())
    };
    line.style = Style::new().fg(color);
    c.decoration.border = Some(line);
    c
}
pub fn centered(s: impl Into<Text<'static>>, w: u16, h: u16) -> Text<'static> {
    place_text(s, w, h, Alignment::Center, VerticalAlignment::Center)
}
pub fn generator(c: Cell, f: impl Fn(u16, u16) -> String + 'static) -> Cell {
    c.generator(move |w, h| centered(f(w, h), w, h))
}
pub fn ratio_grid(which: u8, b: usize) -> FlexBox {
    let shape: &[&[(u16, u16)]] = if which == 2 {
        &[&[(1, 1), (1, 1)], &[(2, 1)], &[(1, 1), (1, 2), (1, 1)]]
    } else {
        &[
            &[(1, 6), (1, 6), (1, 6)],
            &[(2, 4), (2, 4), (3, 4), (3, 4), (3, 4), (4, 4), (4, 4)],
            &[(2, 5), (3, 5), (10, 5), (3, 5), (2, 5)],
            &[(1, 4), (1, 3), (1, 2), (1, 3), (1, 4)],
        ]
    };
    let mut g = if which == 2 {
        FlexBox::horizontal()
    } else {
        FlexBox::new()
    };
    let mut i = 0;
    for ratios in shape {
        let mut row = Row::new();
        for &(rx, ry) in *ratios {
            let mut c = decorated(Cell::new(rx, ry), i, if which == 7 { b } else { 0 });
            if which == 7 {
                let label = if i == 12 {
                    format!("{} (b)", NAMES[b])
                } else {
                    char::from(b'A' + i as u8).to_string()
                };
                c = generator(c, move |_, h| {
                    if h > 1 {
                        format!("{label}\n[{rx}:{ry}]")
                    } else {
                        label.clone()
                    }
                })
            }
            row.push(c);
            i += 1;
        }
        g.push(row)
    }
    g
}
pub fn nested(area: Rect, b: usize, depth: usize) -> FlexBox {
    let c = if area.width < 4 || area.height < 4 || depth == 30 {
        Cell::new(1, 1).generator(move |w, h| {
            centered(
                Text::styled(
                    format!("Depth: {depth}\n{} (b)", NAMES[b]),
                    Style::new().fg(Color::Rgb(255, 255, 255)),
                ),
                w,
                h,
            )
        })
    } else {
        let inner = Rect::new(0, 0, area.width - 2, area.height - 2);
        decorated(Cell::new(1, 1), depth % 15, b).nested(nested(inner, b, depth + 1))
    };
    FlexBox::new().track(Row::new().cell(c))
}
fn banner(bg: usize, fg: u32, bold: bool) -> Cell {
    let mut s = Style::new().bg(rgb24(COLORS[bg])).fg(rgb24(fg));
    if bold {
        s = s.add_modifier(Modifier::BOLD)
    }
    Cell::new(1, 1).style(s)
}
pub fn fixed_rows(fixed: bool) -> FlexBox {
    let label = if fixed {
        "[fixed H:3]"
    } else {
        "[1:1 = 1/1w 1/4h]"
    };
    let row = |name: &'static str, b, fg| {
        Row::new()
            .fixed(if fixed { 3 } else { 0 })
            .cell(generator(banner(b, fg, true), move |w, h| {
                format!("{name} {label}\n{w}x{h}")
            }))
    };
    let side = generator(decorated(Cell::new(1, 2), 3, 3), |w, h| {
        format!("Sidebar\n[1:2 = 1/4w 2/4h]\n{}x{}", w + 2, h + 2)
    });
    let center = generator(decorated(Cell::new(3, 2), 10, 2), move |w, h| {
        format!(
            "Fixed Row Heights Demo\n[3:2 = 3/4w 2/4h] {}x{}\n\nMode: {} (m)\n{}",
            w + 2,
            h + 2,
            if fixed { "Fixed" } else { "Dynamic" },
            if fixed {
                "Header/Footer fixed at 3 rows"
            } else {
                "Header/Footer use ratio heights"
            }
        )
    });
    FlexBox::new()
        .track(row("HEADER", 0, 0xffffff))
        .track(Row::new().cell(side).cell(center))
        .track(row("FOOTER", 1, 0))
}
fn padded(text: String, w: u16, h: u16) -> Text<'static> {
    let mut out = vec![ratatui::text::Line::raw(" ".repeat(w.into()))];
    if w > 2 && h > 1 {
        let lines = place_text(
            text,
            w - 2,
            h.saturating_sub(1),
            Alignment::Left,
            VerticalAlignment::Top,
        );
        for line in lines.lines {
            let mut spans = vec![ratatui::text::Span::raw(" ")];
            spans.extend(line.spans);
            spans.push(ratatui::text::Span::raw(" "));
            out.push(ratatui::text::Line::from(spans))
        }
    }
    out.push(ratatui::text::Line::raw(" ".repeat(w.into())));
    Text::from(out)
}
pub fn fixed_width(fixed: bool, area: Rect) -> FlexBox {
    let mode = if fixed { "Fixed (m)" } else { "Dynamic (m)" };
    let head = generator(banner(10, 0xffffff, true), move |_, _| {
        format!("Column Width Demo - Mode: {mode}")
    });
    let side = decorated(Cell::new(1, 1), 3, 3)
        .fixed_width(if fixed { 20 } else { 0 })
        .generator(move |w, h| {
            padded(
                format!(
                    "Sidebar {}\n{}x{}\n• Home\n• About\n• Settings\n• Profile",
                    if fixed {
                        "[fixed W:20]"
                    } else {
                        "[1:1 = 1/5w 1/3h]"
                    },
                    w + 2,
                    h + 2
                ),
                w,
                h,
            )
        });
    let center = generator(decorated(Cell::new(3, 1), 1, 2), move |w, h| {
        format!(
            "Fixed Column Widths Demo\n{} {}x{}\n\nMode: {mode}\n{}",
            if fixed {
                "[remaining]"
            } else {
                "[3:1 = 3/5w 1/3h]"
            },
            w + 2,
            h + 2,
            if fixed {
                "Sidebar=20, Info=25, Content=remaining"
            } else {
                "Sidebar=1/5, Content=3/5, Info=1/5"
            }
        )
    });
    let info = decorated(Cell::new(1, 1), 12, 4)
        .fixed_width(if fixed { 25 } else { 0 })
        .generator(move |w, h| {
            padded(
                format!(
                    "Info {}\n{}x{}\n📊 Stats\n📈 Charts\n🔔 Alerts",
                    if fixed {
                        "[fixed W:25]"
                    } else {
                        "[1:1 = 1/5w 1/3h]"
                    },
                    w + 2,
                    h + 2
                ),
                w,
                h,
            )
        });
    let foot = generator(banner(14, 0xffffff, false), move |_, _| {
        format!("Terminal: {}x{}", area.width, area.height)
    });
    FlexBox::new()
        .track(Row::new().cell(head))
        .track(Row::new().cell(side).cell(center).cell(info))
        .track(Row::new().cell(foot))
}
pub fn mouse_grid(area: Rect, selected: usize) -> FlexBox {
    let mut g = FlexBox::new();
    let mut idx = 0;
    for (r, ratios) in [&[1, 2, 1][..], &[3, 1], &[1, 1, 1, 1]].iter().enumerate() {
        let mut row = Row::new();
        for &x in *ratios {
            let mut c = decorated(
                Cell::new(x, 1 + r as u16).named(idx.to_string()),
                if idx == selected { 7 } else { 14 },
                if idx == selected { 4 } else { 2 },
            );
            if idx == selected {
                c = c.style(Style::new().add_modifier(Modifier::BOLD))
            }
            row.push(c);
            idx += 1;
        }
        g.push(row)
    }
    let geometry = g.geometry(area);
    let mut idx = 1;
    for (track, bounds) in g.tracks.iter_mut().zip(geometry.tracks) {
        for (c, b) in track.cells.iter_mut().zip(bounds.cells) {
            let r = b.outer;
            c.set_text(format!(
                "cell {idx}\n({},{})-({},{})",
                r.x,
                r.y,
                r.right(),
                r.bottom()
            ));
            idx += 1
        }
    }
    g
}
