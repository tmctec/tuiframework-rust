// TESTMASTER: id=layout_access tier=? parallel=yes
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Position, Rect},
    style::{Color, Modifier, Style},
    text::Text,
};
use std::{
    cell::Cell as Counter,
    rc::Rc,
    time::{Duration, Instant},
};
use tuiframework::layout::*;
use tuiframework::overlays::parse_cells;

fn canvas(grid: &FlexBox, w: u16, h: u16) -> Buffer {
    let mut out = Buffer::empty(Rect::new(0, 0, w, h));
    grid.render(out.area, &mut out);
    out
}

#[test]
fn copy_replace_ids_and_optional_tracks() {
    for mut grid in [FlexBox::new(), FlexBox::horizontal()] {
        let mut t = Row::new();
        for cell in [
            None,
            Some(Cell::new(1, 1).text("one")),
            Some(Cell::new(1, 1).named("two").text("two")),
        ]
        .into_iter()
        .flatten()
        {
            t.push(cell);
        }
        assert_eq!(t.cells.len(), 2);
        assert_eq!(t.by_id("two").unwrap().id, "two");
        assert_eq!(t.cells[0].id, "0");
        assert!(t.by_id("none").is_none());
        let mut detached = vec![t.clone()];
        grid.tracks = detached.clone();
        detached.clear();
        let unchanged = canvas(&grid, 12, 6);
        let mut copied = grid.tracks[0].clone();
        copied.replace_cell(1, Cell::new(1, 1).text("mutated"));
        assert_eq!(copied.cells[1].id, "1");
        assert!(!copied.replace_cell(99, Cell::new(0, 0)));
        assert_eq!(canvas(&grid, 12, 6), unchanged);
        assert!(grid.tracks.get(10).is_none() && grid.cell_mut(0, 10).is_none());
        let c = grid.tracks[0].cells[0].clone();
        let geometry = grid.geometry(Rect::new(0, 0, 12, 6));
        assert_eq!(
            c.content_at(geometry.tracks[0].cells[0]).unwrap(),
            Text::raw("one")
        );
        grid.tracks[0] = copied;
        assert_ne!(canvas(&grid, 12, 6), unchanged);
    }
}

#[test]
fn live_generator_receives_its_actual_bounds_and_resize() {
    let calls = Rc::new(Counter::new(0));
    let count = calls.clone();
    let cell = Cell::new(1, 1).positioned_generator(move |b| {
        count.set(count.get() + 1);
        Text::raw(format!("({},{})", b.outer.x, b.content.width))
    });
    let mut g = FlexBox::new().track(Row::new().cell(Cell::new(1, 1)).cell(cell));
    for (width, want) in [(40, "(20,20)"), (30, "(15,15)"), (30, "(15,15)")] {
        let frame = canvas(&g, width, 1);
        let text = frame.content.iter().map(|c| c.symbol()).collect::<String>();
        assert!(text.trim_start().starts_with(want));
    }
    assert_eq!(calls.get(), 3);
    g.tracks[0].cells[1].decoration = BoxStyle {
        margin: Padding::uniform(1),
        padding: Padding::horizontal(1),
        border: Some(Border::new(BorderType::Plain, Style::new())),
        ..Default::default()
    };
    let bounds = g.geometry(Rect::new(0, 0, 6, 3)).tracks[0].cells[1];
    assert!(bounds.content.is_empty());
    assert_eq!(
        g.tracks[0].cells[1].content_at(bounds).unwrap(),
        Text::raw("(3,0)")
    );
    let _ = canvas(&g, 0, 3);
    assert_eq!(calls.get(), 4);
    let external = Rc::new(Counter::new("one"));
    let value = external.clone();
    let dynamic = FlexBox::new()
        .track(Row::new().cell(Cell::new(1, 1).generator(move |_, _| Text::raw(value.get()))));
    let previous = canvas(&dynamic, 5, 1);
    external.set("two");
    let changed = canvas(&dynamic, 5, 1);
    assert_ne!(changed, previous);
    assert_eq!(changed, canvas(&dynamic, 5, 1));
}

#[test]
fn public_track_distribution_and_arbitrary_alignment() {
    let mut g = FlexBox::new()
        .track(Row::new().cell(Cell::new(1, 1)))
        .track(Row::new().cell(Cell::new(1, 1).fixed_width(2).text("xy")));
    for (pos, x) in [(-2., 0), (0., 0), (0.25, 2), (0.5, 4), (1., 8), (9., 8)] {
        g.track_fraction = Some(pos);
        let geo = g.geometry(Rect::new(0, 0, 10, 2));
        assert_eq!(geo.tracks[1].outer, Rect::new(x, 1, 2, 1));
        assert_eq!(geo.tracks[1].allocated.width, 10);
        assert_eq!(geo.hit(Position::new(x, 1)), Some((1, 0)));
    }
    let mut h = FlexBox::horizontal().track(
        Row::new()
            .cell(Cell::new(4, 1).minimum(0, 7))
            .cell(Cell::new(1, 1)),
    );
    h.area = Rect::new(0, 0, 10, 10);
    let bounds = h.geometry(h.area);
    assert_eq!(bounds.tracks[0].cells[0].outer, Rect::new(0, 0, 10, 7));
    assert_eq!(bounds.tracks[0].cells[1].outer, Rect::new(0, 7, 2, 3));
    h.area.height = 30;
    assert_eq!(h.geometry(h.area).tracks[0].cells[0].outer.height, 15);
    let flat = FlexBox::new().track(Row::new().cell(Cell::new(1, 1).fixed_width(5)));
    let g = flat.geometry(Rect::new(0, 0, 0, 0));
    assert_eq!(g.tracks[0].cells[0].outer, Rect::new(0, 0, 5, 0));
}

#[test]
fn block_width_clipping_padding_and_joins() {
    let wide = Cell::new(1, 1)
        .fixed_width(6)
        .text("a日本")
        .style(Style::new().fg(Color::Red));
    let grid = FlexBox::new().track(Row::new().cell(wide));
    let r = canvas(&grid, 2, 1);
    assert_eq!(r[(0, 0)].symbol(), "a");
    assert_eq!(r[(0, 0)].fg, Color::Red);
    assert_eq!(r[(1, 0)].symbol(), " ");
    for (n, text) in [(0, ""), (2, "ab"), (4, "ab  "), (130, "ab")] {
        let grid = FlexBox::new().track(Row::new().cell(Cell::new(1, 1).text("ab")));
        let b = canvas(&grid, n, 1);
        let actual = b.content.iter().map(|c| c.symbol()).collect::<String>();
        assert_eq!(actual.len(), usize::from(n));
        assert!(actual.starts_with(text));
        assert!(actual.trim_end() == "ab" || n == 0);
    }
    let label = Cell::new(1, 1)
        .align(Alignment::Right, VerticalAlignment::Top)
        .text("ab  ");
    assert_eq!(
        canvas(&FlexBox::new().track(Row::new().cell(label)), 6, 1)
            .content
            .iter()
            .map(|c| c.symbol())
            .collect::<String>(),
        "  ab  "
    );
    let grid = FlexBox::new().track(
        Row::new()
            .cell(Cell::new(1, 3).text("ab\ncd\nef"))
            .cell(Cell::new(1, 1).text("x"))
            .cell(Cell::new(0, 1).text("hidden")),
    );
    let canvas = canvas(&grid, 4, 3);
    let lines = canvas
        .content
        .chunks(4)
        .map(|c| c.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>();
    assert_eq!(lines, ["abx ", "cd  ", "ef  "]);
}

#[test]
fn composing_wrapped_unicode_is_idempotent() {
    use unicode_width::UnicodeWidthStr;
    for word in [
        " Configuration",
        "山田太郎-san",
        "cafe\u{301}s",
        "one two three four",
        "👾👾👾👾",
        "tab\there",
        "a-very-long-hyphenated-word",
    ] {
        for width in 1..=10 {
            let aligned = place_text(
                word.to_owned(),
                width,
                40,
                Alignment::Left,
                VerticalAlignment::Top,
            );
            let mut lines = Vec::new();
            for line in &aligned.lines {
                let s = line.to_string();
                assert_eq!(s.width(), width as usize);
                lines.push(s);
            }
            let result = place_text(
                lines.join("\n"),
                width,
                40,
                Alignment::Left,
                VerticalAlignment::Top,
            );
            assert_eq!(
                result
                    .lines
                    .iter()
                    .map(|l| l.to_string())
                    .collect::<Vec<_>>(),
                lines
            );
        }
    }
}

#[test]
fn terminal_links_and_underlines_scope_to_cells_and_containers() {
    let mut g = FlexBox::new();
    let mut row = Row::new().decorated(BoxStyle {
        text: Style::new().add_modifier(Modifier::UNDERLINED),
        ..Default::default()
    });
    row.effects = TextEffects::linked("https://row.example");
    let mut first = Cell::new(1, 1)
        .ansi("x\x1b]8;id=1;https://a\x1b\\red\x1b]8;;https://b\x07zz\x1b]8;;\x07 y");
    first.effects = TextEffects::linked("https://cell.example");
    row.push(first);
    row.push(Cell::new(1, 1).text("plain"));
    g.push(row);
    let output = g.render_ansi(Rect::new(0, 0, 24, 1));
    let cells = parse_cells(&output, 24);
    assert_eq!(cells[0].paint.hyperlink, ";https://cell.example");
    assert_eq!(cells[1].paint.hyperlink, "id=1;https://a");
    assert_eq!(cells[4].paint.hyperlink, ";https://b");
    assert_eq!(cells[7].paint.hyperlink, ";https://cell.example");
    assert_eq!(cells[12].paint.hyperlink, ";https://row.example");
    assert!(cells.iter().all(|c| c.paint.underline == 1));
    for end in [
        "\x1b[m",
        "\x1b[0m",
        "\x1b[00m",
        "\x1b[24m",
        "\x1b[29m",
        "\x1b[59m",
        "\x1b[4:0m",
        "\x1b[01;00m",
    ] {
        let mut cell = Cell::new(1, 1)
            .ansi(format!("a{end}b"))
            .style(Style::new().underline_color(Color::Green));
        cell.effects.underline = 3;
        let grid = FlexBox::new().track(Row::new().cell(cell));
        let out = grid.render_ansi(Rect::new(0, 0, 3, 1));
        let cells = parse_cells(&out, 3);
        assert_eq!(cells[1].paint.underline, 3);
        assert_eq!(cells[1].paint.underline_color, Color::Indexed(2));
        assert_eq!(cells[2].paint.underline, 0);
    }
    let grid = FlexBox::new().track(
        Row::new()
            .cell(
                Cell::new(1, 1)
                    .fixed_width(3)
                    .ansi("\x1b]8;;https://a\x07abcdef\ngh\x1b]8;;\x1b\\i"),
            )
            .cell(Cell::new(1, 1).text("q")),
    );
    let output = grid.render_ansi(Rect::new(0, 0, 5, 3));
    for (i, line) in output.lines().enumerate() {
        let cells = parse_cells(line, 5);
        assert_eq!(cells[0].paint.hyperlink, ";https://a");
        assert!(cells[3].paint.hyperlink.is_empty());
        if i == 2 {
            assert!(cells[2].paint.hyperlink.is_empty());
        }
    }
}

#[test]
fn bounded_steady_state_mutation_resize_and_horizontal_renders() {
    let initial = Instant::now();
    for mut g in [FlexBox::new(), FlexBox::horizontal()] {
        for a in 1..=4 {
            let mut row = Row::new();
            for b in 1..=5 {
                row.push(Cell::new(b, a).text(format!("cell {a}/{b}")));
            }
            g.push(row);
        }
        let base = canvas(&g, 160, 48);
        for _ in 0..10 {
            assert_eq!(canvas(&g, 160, 48), base);
        }
        g.cell_mut(0, 0).unwrap().set_text("changed");
        assert_ne!(canvas(&g, 160, 48), base);
        let resized = canvas(&g, 157, 45);
        assert_eq!(resized.area, Rect::new(0, 0, 157, 45));
    }
    assert!(initial.elapsed() < Duration::from_secs(20));
}

#[test]
fn precalculation_exposes_tracks_without_invoking_content() {
    let width = 20;
    let mut g = FlexBox::new()
        .track(
            Row::new()
                .cell(Cell::new(1, 2).fixed_height(4))
                .cell(Cell::new(1, 1)),
        )
        .track(Row::new().cell(Cell::new(1, 1).minimum(0, 3)))
        .track(Row::new().cell(Cell::new(1, 9).generator(|_, _| panic!("layout called renderer"))));
    g.area = Rect::new(0, 0, width, 20);
    let assigned = g.geometry(g.area);
    assert_eq!(assigned.tracks[0].outer.height, 4);
    assert_eq!(
        assigned
            .tracks
            .iter()
            .flat_map(|t| t.cells.iter().map(|c| c.outer.height))
            .collect::<Vec<_>>(),
        [4, 2, 3, 13]
    );
    for (ratio, largest, total, want) in [
        (4, 4, 10, 10),
        (3, 4, 10, 7),
        (1, 49, 49, 1),
        (0, 4, 10, 0),
        (2, 4, 0, 0),
    ] {
        let g = FlexBox::horizontal().track(
            Row::new()
                .cell(Cell::new(ratio, 1))
                .cell(Cell::new(largest, 1)),
        );
        let bounds = g.geometry(Rect::new(0, 0, total, 4));
        assert_eq!(bounds.tracks[0].cells[0].outer.width, want);
    }
}
#[test]
fn closed_and_incomplete_links_leave_following_cells_plain() {
    let samples = [
        ("\x1b]8;;https://a\x07a\x1b]8;;\x07b", ";https://a"),
        (
            "\x1b]8;id=1;https://b\x1b\\a\x1b]8;;\x1b\\b",
            "id=1;https://b",
        ),
        ("a\x1b]8;;https://cut", ""),
        ("a\x1b]8;;https://cut\x1b", ""),
        ("a\x1b]8;;https://cut\x1b[m", ""),
    ];
    for (input, link) in samples {
        let cell = Cell::new(1, 1).fixed_width(4).ansi(input);
        let grid = FlexBox::new().track(Row::new().cell(cell).cell(Cell::new(1, 1).text("plain")));
        let output = grid.render_ansi(Rect::new(0, 0, 9, 1));
        let cells = parse_cells(&output, 9);
        assert_eq!(cells[0].paint.hyperlink, link);
        assert!(cells[1..].iter().all(|c| c.paint.hyperlink.is_empty()));
    }
}
