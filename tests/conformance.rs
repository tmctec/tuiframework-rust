mod support;

use serde_json::Value;
use std::time::Duration;
use tuiframework::{
    layout::{Cell, FlexBox, Row},
    overlays::Overlay,
    page::Page,
    ratatui::{
        buffer::Buffer,
        style::{Color, Style},
    },
    tabapp::{Msg, TabApp},
};

fn cells(grid: &mut FlexBox) {
    grid.push(
        Row::new()
            .cell(
                Cell::new(1, 1)
                    .fixed_width(5)
                    .style(Style::new().fg(Color::Rgb(0, 85, 170)))
                    .text("界a"),
            )
            .cell(Cell::new(2, 1).text("body e\u{301}")),
    );
}
#[test]
fn framework_trace() {
    let cases: Value =
        serde_json::from_str(include_str!("../conformance/fixtures/framework.json")).unwrap();
    let mut app: TabApp = TabApp::default();
    let mut one = Page::new("One");
    one.set_content(|g, _, _, _| cells(g));
    app.add_page(one).unwrap();
    app.add_page(Page::new("Two")).unwrap();
    for case in cases
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["case"].as_str().unwrap().starts_with("framework/"))
    {
        let name = case["case"].as_str().unwrap().split('/').nth(1).unwrap();
        let now = Duration::ZERO;
        let msg = match name {
            "initial" | "resize" => Msg::Resize(
                case["width"].as_u64().unwrap() as u16,
                case["height"].as_u64().unwrap() as u16,
            ),
            "tab" | "esc" => Msg::Key(name.into()),
            "dismiss" => Msg::Key("esc".into()),
            "modal" => {
                let mut modal = Overlay::modal();
                modal
                    .set_exit_key("esc")
                    .set_title("界")
                    .set_content_func(cells);
                app.show(modal, now).unwrap();
                Msg::NoOp
            }
            _ => panic!("{name}"),
        };
        let cmd = app.update(msg, now);
        let state = &case["state"];
        let m = &app.model;
        let observed = serde_json::json!({"active_page":m.active_page,"alt_screen":true,"command_emitted":!cmd.is_empty(),"dark_background":m.dark_background,"focused":m.focused,
            "footer_height":m.footer_height,"header_height":m.header_height,"mode":format!("{:?}",m.nav_mode),"mouse_mode":m.mouse_mode as u8,"nav_auto_hide":m.nav_auto_hide,"nav_height":m.nav_height,
            "nav_timeout_ns":m.nav_timeout.as_nanos(),"navigating":m.navigating,"overlays":m.overlay_count,"path":app.path(),"position":m.nav_position as u8,
            "tab_timeout_ns":m.tab_timeout.as_nanos(),"theme":m.theme.palette.name,"title":m.title});
        assert_eq!(observed, *state, "{name}");
        let mut buf = Buffer::empty(app.viewport);
        app.render(app.viewport, &mut buf);
        support::assert_frame(case, &buf);
    }
}
#[path = "conformance/navigation.rs"]
mod navigation;
#[test]
fn chrome() {
    use tuiframework::{styles::rgb24, tabapp::Frame};
    let data: Value =
        serde_json::from_str(include_str!("../conformance/fixtures/framework.json")).unwrap();
    let mut app: TabApp = TabApp::default();
    let mut page = Page::new("Example");
    page.set_content(|g, _, _, _| cells(g));
    app.add_page(page).unwrap();
    app.set_header(|g, _| cells(g));
    let m = &mut app.model;
    m.header_height = 2;
    m.footer_height = 2;
    m.nav_height = 2;
    m.nav_auto_hide = false;
    app.update(Msg::Resize(36, 16), Duration::ZERO);
    for case in data
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["case"].as_str().unwrap().starts_with("chrome/"))
    {
        let m = &mut app.model;
        match case["case"].as_str().unwrap().split('/').nth(1).unwrap() {
            "borders" => {
                m.nav_border = true;
                m.content_border = true;
                m.header_frame = Frame::Double;
                m.footer_frame = Frame::Single
            }
            "filled" => {
                m.header_frame = Frame::Fill;
                m.footer_frame = Frame::Fill
            }
            "gradient" => {
                m.theme.border_blend = vec![rgb24(0xffaabb), rgb24(0x00cc88)];
                m.content_background = Some(rgb24(0x573123))
            }
            "hidden" => {
                m.footer_height = 0;
                m.header_height = 0
            }
            _ => {}
        }
        let mut buf = Buffer::empty(app.viewport);
        app.render(app.viewport, &mut buf);
        support::assert_frame(case, &buf);
    }
}
#[test]
fn rearming_navigation_invalidates_old_deadline() {
    use tuiframework::tabapp::Command;
    let mut a: TabApp = TabApp::default();
    a.add_page(Page::new("One")).unwrap();
    a.add_page(Page::new("Two")).unwrap();
    let sec = Duration::from_secs;
    assert!(a.init(sec(0)).contains(&Command::WakeAt(sec(2))));
    a.update(Msg::Key("tab".into()), sec(1));
    a.tick(sec(2));
    assert!(!a.nav_hidden && a.model.navigating);
    a.tick(sec(3));
    assert!(a.nav_hidden && !a.model.navigating);
    a.update(Msg::ToggleAutoHide, sec(4));
    assert!(!a.nav_hidden);
}
