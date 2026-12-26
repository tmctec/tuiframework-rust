mod support;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
    style::{Color, Style},
};
use serde_json::Value;
use std::time::Duration;
use tuiframework::{
    layout::{render_band, Cell, FrameBands, Row},
    overlays::{Overlay, OverlayStack},
    page::Page,
    styles::theme_by_name,
};

#[test]
fn fixed_sidebar_page_resizes_and_restores_after_a_modal() {
    let mut page: Page = Page::new("Summary");
    page.set_content(|grid, &(), nav, footer| {
        assert_eq!((nav, footer), (0, 0));
        grid.push(
            Row::new()
                .cell(
                    Cell::new(1, 1)
                        .fixed_width(5)
                        .text("界a")
                        .style(Style::new().fg(Color::Rgb(0, 85, 170))),
                )
                .cell(Cell::new(2, 1).text("body e\u{301}")),
        );
    });
    let mut stack = OverlayStack::<()>::new();
    let theme = theme_by_name("Dracula").unwrap();
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../conformance/fixtures/layout.json")).unwrap();
    let mut baseline = None;
    let mut count = 0;
    for case in cases
        .iter()
        .filter(|case| case["case"].as_str().unwrap().starts_with("page-bands/"))
    {
        let name = case["case"].as_str().unwrap();
        let area = Rect::new(
            0,
            0,
            case["width"].as_u64().unwrap() as u16,
            case["height"].as_u64().unwrap() as u16,
        );
        let mut frame = Buffer::empty(area);
        frame.set_style(area, Style::new().bg(theme.palette.bg0));
        let bands = FrameBands::top(area, 1, 0, 0, true);
        render_band(bands.header, &mut frame, |grid| {
            assert_eq!(grid.area, bands.header);
            grid.push(Row::new().cell(Cell::new(1, 1).text("Header")));
        });
        let bounds = page.render_content(bands.page, &mut frame, &(), 0, 0);
        for (i, cell) in bounds.tracks[0].cells.iter().enumerate() {
            let local = cell.outer;
            let reference = &case["state"]["rectangles"][i];
            assert_eq!(
                serde_json::json!([
                    local.x - bands.page.x,
                    local.y - bands.page.y,
                    local.right() - bands.page.x,
                    local.bottom() - bands.page.y
                ]),
                *reference
            );
            assert_eq!(cell.outer, cell.visible);
            assert_eq!(bounds.hit(Position::new(local.x, local.y)), Some((0, i)));
        }
        assert_eq!(bounds.hit(Position::new(0, bands.header.y)), None);
        assert_eq!(bounds.hit(Position::new(area.right(), bands.page.y)), None);
        if name.ends_with("/modal") {
            let mut modal = Overlay::<()>::modal();
            modal
                .set_title("界")
                .set_exit_key("esc")
                .set_content_func(|grid| {
                    grid.push(Row::new().cell(Cell::new(1, 1).text("e\u{301}")));
                });
            stack.show(modal, Duration::ZERO).unwrap();
        }
        if name.ends_with("/dismiss") {
            stack.handle_key("esc");
        }
        assert_eq!(
            stack.len() as u64,
            case["state"]["overlays"].as_u64().unwrap()
        );
        stack.render(area, &mut frame, theme.palette.bg0);
        support::assert_frame(case, &frame);
        if name.ends_with("/resize") {
            baseline = Some(frame.clone());
        }
        if name.ends_with("/dismiss") {
            assert_eq!(Some(frame), baseline);
        }
        count += 1;
    }
    assert_eq!(count, 4);
}
