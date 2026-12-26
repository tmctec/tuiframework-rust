use super::{support, Buffer, Cell, Duration, Msg, Page, Row, TabApp, Value};
use tuiframework::{
    overlays::Overlay,
    tabapp::{Command, Model, NavMode, NavPosition, Section},
};

fn trace(mode: NavMode, position: NavPosition) {
    let data: Value =
        serde_json::from_str(include_str!("../../conformance/fixtures/navigation.json")).unwrap();
    let mut app = TabApp::<i32, i32>::new(0);
    app.bind("x", "Add", Msg::Custom(3)).unwrap();
    let mut bad = Page::new("Bad");
    bad.bind_key("x", "", Msg::Custom(1));
    let conflict = app.add_page(bad).is_err();
    let reserved = app.bind("ctrl+c", "", Msg::Custom(2)).is_err();
    for section in ["Work", "Tools"] {
        let mut s = Section::new(section);
        for name in ["List", "Edit"] {
            let mut p = Page::new(name);
            p.bind_key("y", "Edit", Msg::Custom(1))
                .set_content(move |g, m: &Model<i32>, _, _| {
                    g.push(Row::new().cell(Cell::new(1, 1).text(format!("{name} {}", m.custom))));
                });
            s.pages.push(p)
        }
        app.add_section(s).unwrap();
    }
    app.on_message(|m, msg| {
        if let Msg::Custom(delta) = msg {
            m.custom += delta
        }
        vec![]
    });
    app.set_mode(mode);
    app.set_position(position);
    app.model.nav_height = 4;
    app.side_width = 20;
    let prefix = format!("{mode:?}/{}/", position as u8);
    let mut n = 0;
    for case in data
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["case"].as_str().unwrap().starts_with(&prefix))
    {
        n += 1;
        let id = case["case"].as_str().unwrap();
        let name = id.rsplit('/').next().unwrap();
        let now = Duration::ZERO;
        let cmd = match name {
            "initial" | "resize" => app.update(
                Msg::Resize(
                    case["width"].as_u64().unwrap() as u16,
                    case["height"].as_u64().unwrap() as u16,
                ),
                now,
            ),
            "timer" => {
                app.model.nav_timeout = Duration::from_millis(1);
                let path = app.path().to_vec();
                app.update(Msg::Path(path), now);
                app.update(Msg::Tick, Duration::from_millis(1))
            }
            "modal" => {
                let mut o = Overlay::modal();
                o.set_title("Modal").set_exit_key("esc");
                app.show(o, now).unwrap();
                vec![]
            }
            _ => app.update(
                Msg::Key(
                    match name {
                        "blocked" => "y",
                        "reserved" => "ctrl+c",
                        "dismiss" => "esc",
                        "tab-again" => "tab",
                        other => other,
                    }
                    .into(),
                ),
                now,
            ),
        };
        if name == "reserved" {
            assert_eq!(cmd, [Command::Quit])
        }
        let state = serde_json::json!({"alt_screen":true,"title":"","mouse_mode":0,"path":app.path(),"value":app.model.custom,"command":!cmd.is_empty(),"conflict":conflict,"reserved":reserved,"active_page":app.model.active_page,"navigating":app.model.navigating,"overlays":app.model.overlay_count});
        assert_eq!(state, case["state"], "{id}");
        let mut b = Buffer::empty(app.viewport);
        app.render(app.viewport, &mut b);
        support::assert_frame(case, &b);
    }
    assert_eq!(n, 13);
}
macro_rules! modes{($(($name:ident,$mode:ident,$pos:ident)),*)=>{$(#[test]fn $name(){trace(NavMode::$mode,NavPosition::$pos)})*}}
modes!(
    (compact_top, Compact, Top),
    (compact_left, Compact, Left),
    (expanded_top, Expanded, Top),
    (expanded_left, Expanded, Left),
    (path_top, Path, Top),
    (path_left, Path, Left),
    (columns_top, Columns, Top),
    (columns_left, Columns, Left)
);
