#[path = "../examples/gallery/gallery.rs"]
mod gallery;
mod support;
use serde_json::Value;
use std::time::Duration;
use tuiframework::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    },
    ratatui::{buffer::Buffer, layout::Rect},
    terminal::Application,
};

fn replay(n: u8) {
    let data: Value =
        serde_json::from_str(include_str!("../conformance/fixtures/demos.json")).unwrap();
    let mut app = gallery::Gallery::new(Some(n)).unwrap();
    for case in data.as_array().unwrap().iter().filter(|f| {
        f["case"]
            .as_str()
            .unwrap()
            .starts_with(&format!("demo-{n}/"))
    }) {
        let name = case["case"].as_str().unwrap().split('/').nth(1).unwrap();
        let (w, h) = (
            case["width"].as_u64().unwrap() as u16,
            case["height"].as_u64().unwrap() as u16,
        );
        let event = match name {
            "initial" | "resize" => Event::Resize(w, h),
            "down" => key(KeyCode::Down),
            "right" => key(KeyCode::Right),
            "wheel-down" => mouse(MouseEventKind::ScrollDown, 23, 10),
            s if s.starts_with("click-") => {
                let mut p = s.split('-').skip(1);
                mouse(
                    MouseEventKind::Down(MouseButton::Left),
                    p.next().unwrap().parse().unwrap(),
                    p.next().unwrap().parse().unwrap(),
                )
            }
            s if s.starts_with("key-") => key(KeyCode::Char(s.chars().last().unwrap())),
            _ => panic!("{name}"),
        };
        let cmds = app.on_event(event, Duration::ZERO);
        assert_eq!(
            !cmds.is_empty(),
            case["state"]["command_emitted"].as_bool().unwrap()
        );
        let area = Rect::new(0, 0, w, h);
        let mut out = Buffer::empty(area);
        app.render(area, &mut out);
        assert_eq!(app.settings().title, case["state"]["title"]);
        if let Some(c) = app.cursor() {
            assert_eq!(serde_json::json!([c.x, c.y]), case["state"]["cursor"])
        }
        support::assert_frame(case, &out);
    }
}
fn key(code: KeyCode) -> Event {
    Event::Key(KeyEvent::new(code, KeyModifiers::empty()))
}
fn mouse(kind: MouseEventKind, column: u16, row: u16) -> Event {
    Event::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::empty(),
    })
}
macro_rules! cases {($(($id:literal,$name:ident)),*)=>{$(#[test]fn $name(){replay($id)})*}}
cases!(
    (1, ratio),
    (2, horizontal),
    (3, embedded_table),
    (6, nested),
    (7, borders),
    (8, fixed_rows),
    (9, fixed_width),
    (10, mixed),
    (11, editor),
    (12, aligned),
    (13, mouse_cursor)
);
