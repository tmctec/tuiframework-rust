use super::*;
use tuiframework::crossterm::event::Event;
fn key(d: &mut Demo, k: &str) -> Vec<Command> {
    d.on_event(Event::Key(terminal::key_press(k).unwrap()), Duration::ZERO)
}
fn screen(d: &mut Demo, w: u16, h: u16) -> Buffer {
    let area = Rect::new(0, 0, w, h);
    d.on_event(Event::Resize(w, h), Duration::ZERO);
    let mut b = Buffer::empty(area);
    d.render(area, &mut b);
    b
}
fn lines(b: &Buffer) -> Vec<String> {
    b.content
        .chunks(usize::from(b.area.width))
        .map(|r| r.iter().map(|c| c.symbol()).collect())
        .collect()
}
fn overlay(d: &Demo) -> &Overlay<Msg<Action>> {
    d.app.overlays().top().unwrap()
}
#[test]
fn popup_navigation_display_and_keys() {
    let mut d = Demo::new();
    d.app.navigate(&[1, 0, 0, 2]).unwrap();
    let path = d.app.path().to_vec();
    key(&mut d, "s");
    let o = overlay(&d);
    assert_eq!(
        (
            o.title(),
            o.width_fixed(),
            o.height_fixed(),
            o.z_index,
            o.blocking
        ),
        ("Settings", 66, 26, 50, true)
    );
    for (cursor, h, want) in [
        (0, 10, (0, 10)),
        (5, 10, (0, 10)),
        (9, 10, (4, 10)),
        (15, 10, (6, 10)),
        (3, 16, (0, 16)),
        (3, 21, (0, 16)),
        (7, 0, (7, 1)),
    ] {
        assert_eq!(settings::row_window(cursor, h), want)
    }
    for (i, n) in fields::NAMES.iter().enumerate() {
        let b = screen(&mut d, 80, 24);
        let s = lines(&b).join("\n");
        assert!(s.contains(n), "{i}:{s}");
        assert!(
            s.contains(&format!(
                "↑/↓ row {}/16 · ←/→ or Enter change · r reset · Esc close",
                i + 1
            )),
            "{i}:{s}"
        );
        assert!(n.len() <= 20 && !fields::HELP[i].is_empty() && fields::HELP[i].len() <= 120);
        key(&mut d, "down");
    }
    assert_eq!(d.app.model.custom.setting, 0);
    key(&mut d, "up");
    assert_eq!(d.app.model.custom.setting, 15);
    key(&mut d, "down");
    let before = d.app.model.theme.name().to_owned();
    key(&mut d, "space");
    assert_ne!(d.app.model.theme.name(), before);
    assert!(key(&mut d, "q").contains(&Command::Quit));
    key(&mut d, "esc");
    assert!(d.settings_id.is_none());
    assert_eq!(d.app.path(), path);
    key(&mut d, "s");
    key(&mut d, "down");
    let rows = lines(&screen(&mut d, 80, 24));
    let offset = |v: &str| {
        rows.iter()
            .find_map(|r| r.find(v).map(|n| r[..n].chars().count()))
            .unwrap()
    };
    assert_eq!(offset("Theme "), offset("Key glow"));
    assert_eq!(offset("Nav bar position"), offset("Key glow"));
    key(&mut d, "s");
    assert!(d.settings_id.is_none());
}
#[test]
fn settings_values_and_adjustments() {
    let mut d = Demo::new();
    let data = settings::values(&d.app.model);
    assert_eq!(
        data,
        [
            "Dracula (1/23)",
            "Top",
            "Below header",
            "Compact",
            "On",
            "2.0 s",
            "2.0 s",
            "1 line",
            "None",
            "Off",
            "Off",
            "2 lines",
            "None",
            "On",
            "On",
            "Off"
        ]
    );
    let mut names = std::collections::BTreeSet::new();
    for t in &d.app.model.custom.themes {
        assert!(names.insert(t.name()));
    }
    assert_eq!(
        d.app.model.custom.themes.last().unwrap().name(),
        "Cyberpunk"
    );
    let adjust = |d: &mut Demo, i, delta| {
        d.app.model.custom.setting = i;
        settings::adjust(&mut d.app, delta, Duration::ZERO)
    };
    adjust(&mut d, 0, -1);
    assert_eq!(d.app.model.theme.name(), "Cyberpunk");
    adjust(&mut d, 0, 1);
    assert_eq!(d.app.model.theme.name(), "Dracula");
    adjust(&mut d, 2, 1);
    assert!(!d.app.model.nav_below_header);
    adjust(&mut d, 1, 1);
    assert_eq!(d.app.model.nav_position, NavPosition::Left);
    adjust(&mut d, 2, 1);
    assert!(!d.app.model.nav_below_header);
    assert_eq!(settings::values(&d.app.model)[2], "Sidebar");
    for (i, want) in [
        (1, NavMode::Expanded),
        (-1, NavMode::Compact),
        (-1, NavMode::Columns),
    ] {
        adjust(&mut d, 3, i);
        assert_eq!(d.app.model.nav_mode, want)
    }
    adjust(&mut d, 4, 1);
    assert!(!d.app.model.nav_auto_hide);
    for (i, dir, expected) in [(5, 1, 3000), (6, -1, 1500), (5, 99, 30000), (6, -99, 500)] {
        adjust(&mut d, i, dir);
        assert_eq!(
            if i == 5 {
                d.app.model.nav_timeout
            } else {
                d.app.model.tab_timeout
            },
            Duration::from_millis(expected)
        )
    }
    for i in [7, 11] {
        adjust(&mut d, i, -99);
        assert_eq!(settings::values(&d.app.model)[i], "Hidden");
        adjust(&mut d, i, 1);
        assert_eq!(settings::values(&d.app.model)[i], "1 line");
        adjust(&mut d, i, 2);
        assert_eq!(settings::values(&d.app.model)[i], "3 lines");
        adjust(&mut d, i, 5);
        assert_eq!(settings::values(&d.app.model)[i], "5 lines");
    }
    for (i, delta, expected) in [
        (8, 1, "Single line"),
        (8, 1, "Double line"),
        (8, 1, "Fill"),
        (8, 1, "None"),
        (12, -1, "Fill"),
    ] {
        adjust(&mut d, i, delta);
        assert_eq!(settings::values(&d.app.model)[i], expected)
    }
    for i in [9, 10, 13, 14, 15] {
        adjust(&mut d, i, 1);
    }
    let m = &d.app.model;
    assert!(
        m.content_border
            && m.nav_border
            && !m.key_glow
            && !m.terminal_colors
            && m.follows_background
    );
    key(&mut d, "s");
    key(&mut d, "r");
    assert_eq!(settings::values(&d.app.model), data);
    key(&mut d, "esc");
    assert!(d.settings_id.is_none());
}
#[test]
fn help_and_modal_precedence() {
    let mut d = Demo::new();
    d.app.navigate(&[0, 3, 0, 0]).unwrap();
    key(&mut d, "c");
    key(&mut d, "?");
    let top = overlay(&d);
    assert_eq!(
        (top.title(), top.z_index, top.size(), top.blocking),
        ("Help", 100, 55, true)
    );
    assert!(top.content().contains("bring Modal A to the front"));
    key(&mut d, "esc");
    assert_eq!(overlay(&d).title(), "Modal C");
    key(&mut d, "c");
    key(&mut d, "z");
    assert_eq!((overlay(&d).title(), overlay(&d).z_index), ("Stack 3", 3));
    assert_eq!(
        d.app
            .model
            .open_modals
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["Stack 1", "Stack 2", "Stack 3"]
    );
    key(&mut d, "z");
    assert!(d.app.overlays().is_empty());
    key(&mut d, "f");
    assert!(overlay(&d).content().ends_with("Modal A not open"));
    d.app.update(Msg::ClearOverlays, Duration::ZERO);
    for k in ["a", "b", "f"] {
        key(&mut d, k);
    }
    let z = |id: &str| {
        d.app
            .overlays()
            .get(d.app.model.open_modals[id])
            .unwrap()
            .z_index
    };
    assert!(z("Modal A") > z("Modal B"));
    assert!(d.app.overlays().ids().any(|id| d
        .app
        .overlays()
        .get(id)
        .unwrap()
        .content()
        .ends_with("brought to front")));
    key(&mut d, "x");
    assert_eq!(d.app.model.overlay_count, 1);
    assert!(overlay(&d).content().ends_with("All overlays cleared"));
    assert!(d.app.model.open_modals.is_empty());
    d.app.update(Msg::ClearOverlays, Duration::ZERO);
    for k in ["e", "i", "w"] {
        key(&mut d, k);
    }
    for (z, level) in [(30, Level::Error), (20, Level::Warning), (10, Level::Info)] {
        assert_eq!((overlay(&d).z_index, overlay(&d).level()), (z, Some(level)));
        d.app.update(Msg::DismissOverlay, Duration::ZERO);
    }
    d.app.navigate(&[0, 1, 0, 0]).unwrap();
    for lv in Level::ALL.into_iter().chain([Level::Info]) {
        key(&mut d, "n");
        assert_eq!(overlay(&d).level(), Some(lv));
        assert!(!overlay(&d).content().is_empty());
        d.app.update(Msg::ClearOverlays, Duration::ZERO);
    }
}
#[test]
fn terminal_page_displays_reports_and_progress() {
    let mut d = Demo::new();
    d.app.navigate(&[0, 4, 0, 0]).unwrap();
    let declared = d.settings();
    assert!(declared.focus && declared.colors.is_some());
    assert_eq!(declared.title, "tuiframework demo");
    assert!(d.init(Duration::ZERO).contains(&Command::RequestVersion));
    let b = screen(&mut d, 100, 40);
    for (label, value) in [
        ("Background", "not reported, dark assumed"),
        ("Color profile", "not reported"),
        ("Key chords", "no: bind a fallback"),
        ("Window", "focused"),
        ("Name and version", "not reported"),
        ("Terminal colors", "on"),
        ("Follow terminal", "off"),
        ("Progress bar", "idle"),
    ] {
        assert!(
            lines(&b)
                .iter()
                .any(|s| s.contains(label) && s.contains(value)),
            "{label} {value}"
        );
    }
    d.report_background(false, Duration::ZERO);
    d.report_profile(ColorProfile::TrueColor, Duration::ZERO);
    d.report_keyboard(true, Duration::ZERO);
    d.on_event(Event::FocusLost, Duration::ZERO);
    d.report_version("ghostty 1.2.0", Duration::ZERO);
    for (label, v) in [
        ("Background", "light"),
        ("Window", "not focused"),
        ("Color profile", "TrueColor"),
        ("Key chords", "yes: shift+enter and ctrl+h"),
        ("Name and version", "ghostty 1.2.0"),
    ] {
        assert!(lines(&screen(&mut d, 100, 40))
            .iter()
            .any(|s| s.contains(label) && s.contains(v)))
    }
    key(&mut d, "p");
    for i in 0..=20 {
        d.tick(Duration::from_millis(120 * i));
        assert_eq!(
            d.settings().progress,
            Some((Progress::Normal, (5 * i) as u8))
        );
    }
    d.tick(Duration::from_millis(120 * 21));
    assert_eq!(d.settings().progress, None);
    let c = key(&mut d, "c");
    assert!(c.contains(&Command::CopyToClipboard(d.app.model.theme.name().into())));
    assert!(overlay(&d).content().ends_with(d.app.model.theme.name()));
}

#[test]
fn every_page_borders_and_reversed_band_colors() {
    fn paths(
        s: &Section<State, Action>,
        prefix: &mut Vec<usize>,
        out: &mut Vec<Vec<usize>>,
        depth: usize,
    ) {
        for (i, child) in s.sections.iter().enumerate() {
            prefix.push(i);
            paths(child, prefix, out, depth);
            prefix.pop();
        }
        for i in 0..s.pages.len() {
            let mut path = prefix.clone();
            path.push(i + s.sections.len());
            path.resize(depth, 0);
            out.push(path);
        }
    }
    let mut d = Demo::new();
    let mut all = vec![];
    paths(d.app.root().unwrap(), &mut vec![], &mut all, d.app.depth());
    assert!(all.len() > 10);
    let assert_screen = |b: &Buffer, w: u16, h: u16| {
        assert_eq!(b.area, Rect::new(0, 0, w, h));
        assert_eq!(b.content.len(), usize::from(w) * usize::from(h));
        assert!(b
            .content
            .iter()
            .all(|c| c.bg != tuiframework::ratatui::style::Color::Reset));
    };
    for (w, h) in [(80, 24), (120, 40)] {
        for p in &all {
            d.app.navigate(p).unwrap();
            let b = screen(&mut d, w, h);
            assert_screen(&b, w, h);
            assert!(d.app.page().is_some());
        }
    }
    d.app.navigate(&[1, 1, 0, 0]).unwrap();
    d.app.model.content_border = true;
    d.app.model.nav_border = true;
    d.app.model.header_frame = Frame::Theme;
    d.app.model.footer_frame = Frame::Theme;
    assert_screen(&screen(&mut d, 80, 24), 80, 24);
    key(&mut d, "s");
    let popup = screen(&mut d, 80, 24);
    assert!(lines(&popup).join("\n").contains("Settings"));
    assert_screen(&popup, 80, 24);
    key(&mut d, "esc");
    for f in [
        Frame::None,
        Frame::Single,
        Frame::Double,
        Frame::Theme,
        Frame::Fill,
    ] {
        for height in [0, 1, 3, 6] {
            let mut d = Demo::new();
            d.app.model.header_frame = f;
            d.app.model.footer_frame = f;
            d.app.model.header_height = height;
            d.app.model.footer_height = height;
            let b = screen(&mut d, 80, 24);
            assert_screen(&b, 80, 24);
            let text = lines(&b).join("\n");
            assert_eq!(text.contains("tuiframework demo"), height > 0);
            assert_eq!(text.contains("q Quit"), height > 0);
        }
    }
    let mut d = Demo::new();
    for t in d.app.model.custom.themes.clone() {
        d.app.update(Msg::Theme(t.clone()), Duration::ZERO);
        d.app.model.header_frame = Frame::Fill;
        d.app.model.footer_frame = Frame::Fill;
        let b = screen(&mut d, 80, 24);
        assert_screen(&b, 80, 24);
        for (ys, style) in [
            (0..d.app.model.header_height, t.header_fill),
            (24 - d.app.model.footer_height..24, t.footer_fill),
        ] {
            for y in ys {
                for x in 0..80 {
                    let c = &b[(x, y)];
                    assert_eq!(Some(c.bg), style.bg, "{} ({x},{y})", t.name());
                    if c.symbol() != " " {
                        assert_eq!(
                            Some(c.fg),
                            style.fg,
                            "{} ({x},{y})={}",
                            t.name(),
                            c.symbol()
                        );
                    }
                }
            }
        }
    }
}
#[test]
fn headless_settings_stream() {
    let mut d = Demo::new();
    let mut out = vec![];
    let events = ["s", "space", "esc", "q"]
        .into_iter()
        .enumerate()
        .map(|(i, k)| {
            (
                Duration::from_millis(i as u64),
                Event::Key(terminal::key_press(k).unwrap()),
            )
        });
    terminal::run_stream(
        &mut d,
        &mut out,
        Rect::new(0, 0, 80, 24),
        events,
        ColorProfile::Ansi256,
    )
    .unwrap();
    let s = String::from_utf8(out).unwrap();
    for label in [
        "Settings",
        "tuiframework demo",
        "\x1b[?1049h",
        "\x1b[?1049l",
        "\x1b[>0q",
    ] {
        assert!(s.contains(label), "missing {label:?}");
    }
    assert_eq!(d.app.model.overlay_count, 0);
    assert_eq!(d.app.model.color_profile, ColorProfile::Ansi256);
}

#[test]
fn reset_emits_only_differences_in_order() {
    let mut d = Demo::new();
    assert!(settings::reset_messages(&d.app.model).is_empty());
    key(&mut d, "s");
    let id = d.settings_id;
    key(&mut d, "down");
    key(&mut d, "enter");
    assert_eq!(d.settings_id, id);
    let m = &mut d.app.model;
    m.theme = (*m.custom.themes[3]).clone();
    m.nav_position = NavPosition::Left;
    m.nav_below_header = false;
    m.nav_mode = NavMode::Expanded;
    m.nav_auto_hide = false;
    m.nav_timeout = Duration::from_secs(9);
    m.tab_timeout = Duration::from_secs(4);
    m.header_height = 3;
    m.header_frame = Frame::Fill;
    m.nav_border = true;
    m.content_border = true;
    m.footer_height = 4;
    m.footer_frame = Frame::Double;
    m.key_glow = false;
    m.terminal_colors = false;
    m.follows_background = true;
    let diff = settings::reset_messages(m);
    assert_eq!(diff.len(), 16);
    assert!(matches!(&diff[0],Msg::Theme(t) if t.name()==m.custom.themes[0].name()));
    assert!(matches!(&diff[5],Msg::SetNavTimeout(d) if *d==Duration::from_secs(2)));
    assert!(matches!(diff[7], Msg::SetHeaderHeight(1)));
    assert!(matches!(diff[8], Msg::SetHeaderFrame(Frame::None)));
    assert!(matches!(diff[11], Msg::SetFooterHeight(2)));
    assert!(matches!(diff[12], Msg::SetFooterFrame(Frame::None)));
    key(&mut d, "r");
    assert_eq!(d.settings_id, id);
    assert!(settings::reset_messages(&d.app.model).is_empty());
    let r = &mut d.app.model.custom.pending;
    r.extend([Action::Modal('A'), Action::Modal('B'), Action::Front('A')]);
    d.actions(Duration::ZERO);
    let a = d.app.model.open_modals["Modal A"];
    let b = d.app.model.open_modals["Modal B"];
    assert!(a < b);
    assert!(d.app.overlays().get(a).unwrap().z_index > d.app.overlays().get(b).unwrap().z_index);
}

#[test]
fn action_fields_route_both_axes_and_modal_ids() {
    fn act(d: &mut Demo, a: Action) {
        d.app.model.custom.pending.push(a);
        d.actions(Duration::ZERO);
    }
    let mut d = Demo::new();
    act(&mut d, Action::Settings);
    act(&mut d, Action::Row(5));
    assert_eq!(d.app.model.custom.setting, 5);
    act(&mut d, Action::Adjust(1));
    assert_eq!(d.app.model.nav_timeout, Duration::from_secs(3));
    act(&mut d, Action::Adjust(-1));
    assert_eq!(d.app.model.nav_timeout, Duration::from_secs(2));
    act(&mut d, Action::Row(-4));
    assert_eq!(d.app.model.custom.setting, 1);
    act(&mut d, Action::Close);
    act(&mut d, Action::Theme(3));
    assert_eq!(
        d.app.model.theme.name(),
        d.app.model.custom.themes[3].name()
    );
    act(&mut d, Action::Theme(-2));
    assert_eq!(
        d.app.model.theme.name(),
        d.app.model.custom.themes[1].name()
    );
    for ((dx, dy), want) in [
        ((1, 0), (2, 1)),
        ((0, -1), (2, 0)),
        ((-1, 1), (1, 1)),
        ((i8::MAX, i8::MIN), (2, 0)),
    ] {
        act(&mut d, Action::Move(dx, dy));
        assert_eq!(d.app.model.custom.cursor, want);
    }
    for id in ['A', 'B', 'C'] {
        act(&mut d, Action::Modal(id));
        let title = format!("Modal {id}");
        let o = d
            .app
            .overlays()
            .get(d.app.model.open_modals[&title])
            .unwrap();
        assert_eq!(o.title(), title);
    }
    for id in ['B', 'C', 'A'] {
        act(&mut d, Action::Front(id));
        let title = format!("Modal {id}");
        assert_eq!(d.app.overlays().top().unwrap().title(), title);
        assert!(d
            .app
            .overlays()
            .ids()
            .any(|k| d.app.overlays().get(k).unwrap().message()
                == Some(&format!("{title} brought to front"))));
    }
    act(&mut d, Action::Modal('B'));
    act(&mut d, Action::Front('B'));
    assert!(!d.app.model.open_modals.contains_key("Modal B"));
    assert!(d
        .app
        .overlays()
        .ids()
        .any(|k| d.app.overlays().get(k).unwrap().message() == Some("Modal B not open")));
    let before = d.app.model.overlay_count;
    act(&mut d, Action::Front('Z'));
    act(&mut d, Action::Modal('Z'));
    assert_eq!(d.app.model.overlay_count, before);
}
