mod support;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Style},
    text::Text,
};
use serde_json::Value;
use tuiframework::layout::{Border, BorderType, BoxStyle, Cell, FlexBox, Padding, Row};

fn rect(value: &Value) -> Rect {
    let v = value.as_array().unwrap();
    let n = |i: usize| u16::try_from(v[i].as_u64().unwrap()).unwrap();
    Rect::new(n(0), n(1), n(2) - n(0), n(3) - n(1))
}

fn cases(source: &str) -> Vec<Value> {
    serde_json::from_str(source).unwrap()
}

#[test]
fn go_layout_and_hits_through_resize_and_mutation() {
    let mut grid = FlexBox::new().track(
        Row::new()
            .cell(
                Cell::new(1, 1)
                    .fixed_width(5)
                    .style(Style::new().fg(Color::Rgb(0, 85, 170)))
                    .text("界a"),
            )
            .cell(Cell::new(2, 1).generator(|_, _| Text::raw("body e\u{0301}"))),
    );
    let mut count = 0;
    for case in cases(include_str!("../conformance/fixtures/framework.json")) {
        let name = case["case"].as_str().unwrap();
        if !name.starts_with("layout/") {
            continue;
        }
        if name == "layout/mutation" {
            let left = grid.cell_mut(0, 0).unwrap();
            left.set_text("L");
            left.fixed_width = 3;
        }
        let area = Rect::new(
            0,
            0,
            case["width"].as_u64().unwrap() as u16,
            case["height"].as_u64().unwrap() as u16,
        );
        let mut frame = Buffer::empty(area);
        grid.render(area, &mut frame);
        support::assert_frame(&case, &frame);
        let geometry = grid.geometry(area);
        for (i, bounds) in geometry.tracks[0].cells.iter().enumerate() {
            assert_eq!(
                bounds.outer,
                rect(&case["state"]["rectangles"][i]),
                "{name}"
            );
            assert_eq!(
                bounds.content,
                rect(&case["state"]["content_rectangles"][i]),
                "{name}"
            );
        }
        for (x, id, hit) in [(0, "0", "hit_left"), (5, "1", "hit_right")] {
            assert_eq!(
                grid.cell_at(area, Position::new(x, 0))
                    .is_some_and(|c| c.id == id),
                case["state"][hit],
                "{name}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 5);
}

#[test]
fn nested_column_grid_in_a_flexible_page_cell() {
    let decoration = BoxStyle {
        border: Some(Border::new(
            BorderType::Rounded,
            Style::new().fg(Color::Rgb(153, 119, 51)),
        )),
        padding: Padding::horizontal(1),
        ..Default::default()
    };
    let child = FlexBox::horizontal()
        .track(Row::new().cell(Cell::new(1, 1).fixed_width(3).text("柔")))
        .track(
            Row::new()
                .cell(Cell::new(1, 1).fixed_height(2).text("e\u{0301} x"))
                .cell(Cell::new(1, 2).text("Z")),
        );
    let grid = FlexBox::new().track(
        Row::new()
            .cell(
                Cell::new(1, 1)
                    .fixed_width(7)
                    .decorated(decoration)
                    .text("a界\nlong word"),
            )
            .cell(Cell::new(1, 1).nested(child.clone())),
    );
    let mut count = 0;
    for case in cases(include_str!("../conformance/fixtures/layout.json")) {
        if !case["case"].as_str().unwrap().starts_with("nested/") {
            continue;
        }
        let area = Rect::new(
            0,
            0,
            case["width"].as_u64().unwrap() as u16,
            case["height"].as_u64().unwrap() as u16,
        );
        let mut frame = Buffer::empty(area);
        grid.render(area, &mut frame);
        support::assert_frame(&case, &frame);
        let layout = grid.geometry(area);
        for (i, cell) in layout.tracks[0].cells.iter().enumerate() {
            assert_eq!(cell.outer, rect(&case["state"]["rectangles"][i]));
            assert_eq!(cell.content, rect(&case["state"]["content_rectangles"][i]));
        }
        let body = layout.tracks[0].cells[1].content;
        let nested = child.geometry(body);
        for (i, cell) in nested
            .tracks
            .iter()
            .flat_map(|track| &track.cells)
            .enumerate()
        {
            let mut expected = rect(&case["state"]["child_rectangles"][i]);
            expected.x += body.x;
            expected.y += body.y;
            assert_eq!(cell.outer, expected);
        }
        count += 1;
    }
    assert_eq!(count, 3);
}

#[test]
fn tracks_apply_minima_and_largest_ratio_remainders() {
    let make = |r, m, f| Cell::new(r, 1).minimum(m, 0).fixed_width(f);
    let cases = [
        (
            10,
            vec![make(1, 0, 0), make(1, 0, 0), make(1, 0, 0)],
            vec![4, 3, 3],
        ),
        (
            11,
            vec![make(3, 0, 0), make(1, 0, 0), make(3, 0, 0), make(1, 0, 0)],
            vec![5, 1, 4, 1],
        ),
        (
            10,
            vec![make(4, 9, 0), make(1, 1, 0), make(1, 0, 0)],
            vec![9, 1, 0],
        ),
        (
            10,
            vec![make(1, 0, 12), make(1, 3, 0), make(1, 0, 0)],
            vec![12, 3, 0],
        ),
        (5, vec![make(0, 0, 0), make(2, 0, 0)], vec![0, 5]),
    ];
    for (width, cells, expected) in cases {
        let row = cells.into_iter().fold(Row::new(), Row::cell);
        let grid = FlexBox::new().track(row);
        let g = grid.geometry(Rect::new(0, 0, width, 1));
        assert_eq!(
            g.tracks[0]
                .cells
                .iter()
                .map(|r| r.outer.width)
                .collect::<Vec<_>>(),
            expected
        );
    }
}

#[test]
fn nonzero_origin_alignment_clipping_and_nested_input() {
    use ratatui::layout::Alignment;
    use tuiframework::layout::VerticalAlignment;
    let child = FlexBox::new().track(Row::new().cell(Cell::new(1, 1).text("X").named("child")));
    let mut flex = FlexBox::new()
        .track(
            Row::new()
                .fixed(1)
                .cell(Cell::new(1, 1).fixed_width(9).text("123456789")),
        )
        .track(
            Row::new().fixed(3).cell(
                Cell::new(1, 1)
                    .fixed_width(5)
                    .border(Border::new(BorderType::Plain, Style::new()))
                    .nested(child),
            ),
        );
    flex.track_alignment = Alignment::Center;
    flex.decoration.vertical = VerticalAlignment::Bottom;
    let area = Rect::new(8, 4, 9, 8);
    let g = flex.geometry(area);
    assert_eq!(g.tracks[1].outer, Rect::new(10, 9, 5, 3));
    assert_eq!(
        flex.deepest_cell_at(area, Position::new(11, 10))
            .unwrap()
            .id,
        "child"
    );
    assert_eq!(
        flex.deepest_cell_at(area, Position::new(10, 10))
            .unwrap()
            .id,
        "0"
    );
    assert!(flex.deepest_cell_at(area, Position::new(8, 10)).is_none());
    let mut frame = Buffer::empty(Rect::new(9, 8, 4, 4));
    flex.render(area, &mut frame);
    assert_eq!(frame[(9, 8)].symbol(), "2");
    assert_eq!(frame[(10, 9)].symbol(), "┌");
    assert_eq!(frame[(11, 10)].symbol(), "X");
}

#[test]
fn generator_can_style_a_whole_aligned_header() {
    use ratatui::{layout::Alignment, style::Modifier};
    use tuiframework::layout::{place_text, VerticalAlignment};
    let mut case = cases(include_str!("../conformance/fixtures/demos.json"))
        .into_iter()
        .find(|c| c["case"] == "demo-8/initial")
        .unwrap();
    case["height"] = 3.into();
    case["frame"].as_array_mut().unwrap().truncate(3);
    let area = Rect::new(0, 0, 72, 3);
    let header = Cell::new(1, 1)
        .style(
            Style::new()
                .fg(Color::Rgb(255, 255, 255))
                .bg(Color::Rgb(252, 92, 101))
                .add_modifier(Modifier::BOLD),
        )
        .generator(|w, h| {
            place_text(
                format!("HEADER [fixed H:3]\n{w}x{h}"),
                w,
                h,
                Alignment::Center,
                VerticalAlignment::Center,
            )
        });
    let mut screen = Buffer::empty(area);
    FlexBox::new()
        .track(Row::new().cell(header))
        .render(area, &mut screen);
    support::assert_frame(&case, &screen);
}
