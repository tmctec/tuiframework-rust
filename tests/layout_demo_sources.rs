// TESTMASTER: id=layout_demo_sources tier=? parallel=yes
#[path = "../examples/gallery/gallery.rs"]
mod gallery;
mod support;
use gallery::Gallery;
use ratatui::{
    buffer::Buffer,
    layout::{Position, Rect},
};
use serde_json::Value;
use std::time::Duration;
use tuiframework::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
    },
    tabapp::Command,
    terminal::Application,
};

fn press(app: &mut Gallery, key: KeyCode, mods: KeyModifiers) -> Vec<Command> {
    app.on_event(Event::Key(KeyEvent::new(key, mods)), Duration::ZERO)
}
fn mouse(app: &mut Gallery, kind: MouseEventKind, x: u16, y: u16) -> Vec<Command> {
    app.on_event(
        Event::Mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::empty(),
        }),
        Duration::ZERO,
    )
}
fn draw(app: &mut Gallery, area: Rect) -> Buffer {
    let mut b = Buffer::empty(area);
    app.render(area, &mut b);
    b
}
fn rows(b: &Buffer) -> Vec<String> {
    (0..b.area.height)
        .map(|y| (0..b.area.width).map(|x| b[(x, y)].symbol()).collect())
        .collect()
}
fn find(b: &Buffer, needle: &str) -> Position {
    for y in 0..b.area.height {
        for x in 0..b.area.width {
            if needle.chars().enumerate().all(|(k, c)| {
                x + (k as u16) < b.area.width && b[(x + k as u16, y)].symbol() == c.to_string()
            }) {
                return Position::new(x, y);
            }
        }
    }
    panic!("missing {needle} at {:?}", b.area)
}
fn replay(id: u8) {
    let mut app = Gallery::new(Some(id)).unwrap();
    let mut count = 0;
    for line in include_str!("layout_oracle/demos.jsonl").lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        if !case["case"]
            .as_str()
            .unwrap()
            .starts_with(&format!("review-{id}/"))
        {
            continue;
        }
        let area = Rect::new(
            0,
            0,
            case["width"].as_u64().unwrap() as u16,
            case["height"].as_u64().unwrap() as u16,
        );
        let key = case["state"]["event"].as_str().unwrap();
        let cmds = match key {
            "initial" | "tiny" | "zero" => {
                app.on_event(Event::Resize(area.width, area.height), Duration::ZERO)
            }
            "right" => press(&mut app, KeyCode::Right, KeyModifiers::empty()),
            "left" => press(&mut app, KeyCode::Left, KeyModifiers::empty()),
            "down" => press(&mut app, KeyCode::Down, KeyModifiers::empty()),
            "esc" => press(&mut app, KeyCode::Esc, KeyModifiers::empty()),
            "enter" => press(&mut app, KeyCode::Enter, KeyModifiers::empty()),
            "ctrl+s" => press(&mut app, KeyCode::Char('s'), KeyModifiers::CONTROL),
            "backspace" => press(&mut app, KeyCode::Backspace, KeyModifiers::empty()),
            "click-header" => mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 47, 13),
            "wheel-up" => mouse(&mut app, MouseEventKind::ScrollUp, 48, 15),
            "wheel-down" => mouse(&mut app, MouseEventKind::ScrollDown, 48, 15),
            k if k.starts_with("paste:") => {
                app.on_event(Event::Paste(k[6..].into()), Duration::ZERO)
            }
            k => press(
                &mut app,
                KeyCode::Char(k.chars().next().unwrap()),
                KeyModifiers::empty(),
            ),
        };
        assert_eq!(!cmds.is_empty(), case["state"]["command"]);
        let out = draw(&mut app, area);
        support::assert_frame(&case, &out);
        assert_eq!(
            app.cursor()
                .map(|p| serde_json::json!([p.x, p.y]))
                .unwrap_or_default(),
            case["state"]["cursor"]
        );
        count += 1;
    }
    assert!(count > 1);
}
#[test]
fn filter_paste_backspace_sort_and_scroll() {
    replay(3);
}
#[test]
fn border_cycle_and_short_cells() {
    replay(7);
}
#[test]
fn dynamic_header_persists() {
    replay(10);
}
#[test]
fn fixed_and_ratio_editor() {
    replay(11);
}
#[test]
fn mouse_cursor_cycles_hides_and_shrinks() {
    replay(13);
}

#[test]
fn gallery_input_offset_about_and_copy_to_surrounding_cells() {
    let area = Rect::new(0, 0, 120, 40);
    let mut app = Gallery::new(None).unwrap();
    assert!(matches!(
        &press(&mut app, KeyCode::Char('q'), KeyModifiers::empty())[..],
        [Command::Quit]
    ));
    let _ = draw(&mut app, area);
    press(&mut app, KeyCode::Char(' '), KeyModifiers::empty());
    for i in 0..11 {
        let before = draw(&mut app, area);
        press(&mut app, KeyCode::Char('a'), KeyModifiers::empty());
        let about = draw(&mut app, area);
        assert_ne!(before, about, "demo {i} about");
        assert_eq!(before[(0, 0)], about[(0, 0)], "header remains visible");
        assert_eq!(
            before[(119, 39)],
            about[(119, 39)],
            "outer content remains visible"
        );
        press(&mut app, KeyCode::Char('a'), KeyModifiers::empty());
        assert_eq!(draw(&mut app, area), before);
        press(&mut app, KeyCode::Tab, KeyModifiers::empty());
    }
    for _ in 0..2 {
        press(&mut app, KeyCode::Tab, KeyModifiers::empty());
    }
    let frame = draw(&mut app, area);
    let p = find(&frame, "Montgomery");
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), p.x, p.y);
    let chosen = draw(&mut app, area);
    assert_ne!(chosen[(p.x, p.y)].bg, frame[(p.x, p.y)].bg);
    for _ in 0..16 {
        press(&mut app, KeyCode::Enter, KeyModifiers::empty());
        if rows(&draw(&mut app, area))
            .join("\n")
            .matches("Montgomery")
            .count()
            > 1
        {
            return;
        }
    }
    panic!("Enter did not copy the clicked value into the surrounding grid");
}

#[test]
fn gallery_about_and_cursor_at_small_sizes() {
    let mut app = Gallery::new(None).unwrap();
    press(&mut app, KeyCode::Char(' '), KeyModifiers::empty());
    for _ in 0..11 {
        for area in [
            Rect::new(0, 0, 0, 0),
            Rect::new(0, 0, 1, 1),
            Rect::new(0, 0, 10, 3),
        ] {
            press(&mut app, KeyCode::Char('a'), KeyModifiers::empty());
            assert_eq!(
                draw(&mut app, area).content.len(),
                area.width as usize * area.height as usize
            );
            press(&mut app, KeyCode::Char('a'), KeyModifiers::empty());
        }
        press(&mut app, KeyCode::Tab, KeyModifiers::empty());
    }
    press(&mut app, KeyCode::BackTab, KeyModifiers::SHIFT);
    let area = Rect::new(0, 0, 100, 30);
    let frame = draw(&mut app, area);
    let pos = find(&frame, "cell 6");
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        pos.x,
        pos.y,
    );
    assert_eq!(app.cursor(), Some(pos));
}

#[test]
fn every_demo_initializes_without_commands_and_quits_from_its_live_view() {
    for n in [1, 2, 3, 6, 7, 8, 9, 10, 11, 12, 13] {
        let mut demo = Gallery::new(Some(n)).unwrap();
        assert!(demo.init(Duration::ZERO).is_empty());
        let _ = draw(&mut demo, Rect::new(0, 0, 72, 24));
        assert!(matches!(
            &press(&mut demo, KeyCode::Char('q'), KeyModifiers::empty())[..],
            [Command::Quit]
        ));
    }
}
