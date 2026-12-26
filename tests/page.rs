use std::collections::BTreeMap;
use tuiframework::{
    layout::{FlexBox, Row},
    page::Page,
    ratatui::style::Color,
    styles::Border,
};

#[test]
fn default_page_and_footer_replacement() {
    let mut page: Page = Page::default();
    assert!(page.name.is_empty());
    assert!(page.content.is_none());
    assert!(page.bindings.is_empty() && page.footer.is_empty());
    assert_eq!(page.border_color, None);
    assert_eq!(page.border_style, None);
    page.bind_key("a", "Act", ()).add_footer_item("q", "Quit");
    assert!(page.has_key("a"));
    assert_eq!(page.footer["q"], "Quit");

    page.set_footer(BTreeMap::from([("a".into(), "Action".into())]))
        .add_footer_item("b", "Back");
    assert_eq!(page.footer.len(), 2);
    assert_eq!(page.footer["a"], "Action");
    page.set_footer(BTreeMap::new())
        .add_footer_item("c", "Copy");
    assert_eq!(page.footer, BTreeMap::from([("c".into(), "Copy".into())]));
}

#[test]
fn binding_lifecycle_and_space_alias() {
    let mut page: Page<(), u8> = Page::new("Orders");
    page.bind_key("r", "Refresh", 1)
        .bind_key("up", "", 2)
        .bind_key(" ", "Pause", 3);
    assert_eq!(page.name, "Orders");
    assert_eq!(page.bindings.len(), 3);
    assert!(page.has_key("r") && page.has_key("space") && page.has_key("up"));
    assert!(!page.has_key("x"));
    assert_eq!(page.bindings["up"].label, "");
    page.bind_key("r", "Reload", 4);
    let binding = &page.bindings["r"];
    assert_eq!(
        (&*binding.key, &*binding.label, binding.message),
        ("r", "Reload", 4)
    );
    page.unbind_key("r")
        .unbind_key("space")
        .unbind_key("never-bound");
    assert_eq!(page.bindings.len(), 1);
    assert!(!page.has_key(" "));
}

#[test]
fn content_arguments_and_page_appearance() {
    let mut page: Page<u32> = Page::new("Device");
    let color = Color::Rgb(0x12, 0x34, 0x56);
    page.set_border_color(color)
        .set_border_style(Border::Double);
    assert_eq!(page.border_color, Some(color));
    assert_eq!(page.border_style, Some(Border::Double));
    page.set_content(|grid, model, nav, footer| {
        assert_eq!((*model, nav, footer), (42, 3, 2));
        grid.push(Row::new());
    });
    let mut grid = FlexBox::new();
    page.content.unwrap()(&mut grid, &42, 3, 2);
    assert_eq!(grid.tracks.len(), 1);
}

#[test]
fn key_name_normalization_preserves_nonspace_names() {
    for (input, expected) in [
        (" ", "space"),
        ("space", "space"),
        ("s", "s"),
        ("", ""),
        ("shift+tab", "shift+tab"),
        ("  ", "  "),
    ] {
        assert_eq!(tuiframework::page::normalize_key(input), expected);
    }
}

#[test]
fn orders_example_builds_content_and_labels() {
    use tuiframework::{
        layout::Cell,
        ratatui::{buffer::Buffer, layout::Rect},
    };

    let mut orders: Page = Page::new("Orders");
    orders
        .set_content(|box_, _, _, _| {
            box_.push(Row::new().cell(Cell::new(1, 1).text("3 open orders")));
        })
        .bind_key("r", "Refresh", ())
        .bind_key("up", "", ())
        .add_footer_item("↑/↓", "Select");
    assert_eq!(orders.name, "Orders");
    assert!(orders.has_key("r") && !orders.has_key("x"));
    assert_eq!(orders.bindings["r"].label, "Refresh");
    assert_eq!(orders.footer["↑/↓"], "Select");

    let mut layout = FlexBox::new();
    orders.content.unwrap()(&mut layout, &(), 0, 0);
    let viewport = Rect::new(0, 0, 20, 1);
    let mut buffer = Buffer::empty(viewport);
    layout.render(viewport, &mut buffer);
    let text: String = buffer.content.iter().map(|cell| cell.symbol()).collect();
    assert_eq!(text.trim_end(), "3 open orders");
}
