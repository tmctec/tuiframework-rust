use std::{rc::Rc, time::Duration};
use tuiframework::{
    crossterm::event::{
        Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent,
        MouseEventKind,
    },
    overlays::{Level, Overlay},
    page::Page,
    ratatui::{buffer::Buffer, layout::Rect, style::Color},
    styles::{rgb24, theme_by_name},
    tabapp::{
        ColorProfile, Command, Frame, Model, MouseMode, Msg, NavMode, NavPosition, Progress,
        Section, TabApp,
    },
    terminal::{key_name, key_press, Application},
};
type App = TabApp<Vec<String>, String>;
const T: Duration = Duration::ZERO;
fn press(a: &mut App, k: &str) -> Vec<Command> {
    a.on_event(Event::Key(key_press(k).unwrap()), T)
}
fn add(a: &mut App, label: &str) {
    a.add_page(Page::new(label)).unwrap();
}
fn sized(a: &mut App, w: u16, h: u16) -> Buffer {
    a.update(Msg::Resize(w, h), T);
    let mut b = Buffer::empty(a.viewport);
    a.render(a.viewport, &mut b);
    b
}
fn plain(b: &Buffer) -> String {
    if b.area.is_empty() {
        return String::new();
    }
    b.content
        .chunks(usize::from(b.area.width))
        .map(|r| r.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}
fn recorder() -> App {
    let mut a = App::default();
    a.on_message(|m, msg| {
        let label = match msg {
            Msg::Custom(v) => v.clone(),
            Msg::Input(e) => format!("{e:?}"),
            Msg::KeyDisambiguation(_) => format!("disambiguation={}", m.key_disambiguation),
            Msg::Focus(_) => format!("focus={}", m.focused),
            Msg::ColorProfile(p) => format!("{p:?}"),
            Msg::Background(_) => format!("dark={}", m.dark_background),
            _ => return vec![],
        };
        m.custom.push(label);
        vec![]
    });
    a
}
#[test]
fn named_chords_and_terminal_input() {
    for k in [
        "a",
        "s",
        "?",
        "1",
        "+",
        "-",
        "/",
        "é",
        "A",
        "Z",
        "space",
        "enter",
        "tab",
        "esc",
        "backspace",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "pgup",
        "pgdown",
        "insert",
        "delete",
        "f1",
        "f5",
        "f12",
        "shift+tab",
        "shift+enter",
        "ctrl+c",
        "ctrl+q",
        "ctrl+h",
        "ctrl+right",
        "ctrl+left",
        "alt+x",
        "ctrl+alt+x",
        "ctrl+shift+a",
        "super+space",
        "ctrl++",
        "meta+m",
        "hyper+h",
    ] {
        assert_eq!(key_name(key_press(k).unwrap()), k);
    }
    let mut a = recorder();
    let mut p = Page::new("Keys");
    for k in ["enter", "shift+enter", "ctrl+h", "backspace", " "] {
        p.bind_key(k, format!("do {k}"), Msg::Custom(k.into()));
    }
    a.add_page(p).unwrap();
    for k in ["shift+enter", "ctrl+h", "enter", "backspace", "space"] {
        press(&mut a, k);
    }
    assert_eq!(
        a.model.custom,
        ["shift+enter", "ctrl+h", "enter", "backspace", " "]
    );
    assert!(a.footer_line().to_string().contains("space do"));
    a.model.custom.clear();
    for c in ['s', 'q'] {
        let event = Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char(c),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        ));
        assert!(a.on_event(event.clone(), T).is_empty());
        assert_eq!(a.model.custom.last().unwrap(), &format!("{event:?}"));
    }
    assert!(a.on_event(Event::Paste("qs".into()), T).is_empty());
    assert_eq!(a.model.custom[2], "Paste(\"qs\")");
    a.update(Msg::KeyDisambiguation(true), T);
    a.update(Msg::KeyDisambiguation(false), T);
    assert_eq!(
        &a.model.custom[3..],
        ["disambiguation=true", "disambiguation=false"]
    );
    a.page_mut().unwrap().unbind_key(" ");
    assert!(!a.page().unwrap().has_key("space"));
    a.bind(" ", "Everywhere", Msg::Custom("universal".into()))
        .unwrap();
    assert_eq!(a.bindings["space"].key, "space");
    press(&mut a, "space");
    assert_eq!(a.model.custom.last().unwrap(), "universal");
    a.unbind(" ");
    assert!(!a.bindings.contains_key("space"));
    a.set_navigation_keys(" ", " ");
    assert_eq!((&*a.forward_key, &*a.reverse_key), ("space", "space"));
    let mut o: Overlay<Msg<String>> = Overlay::modal();
    o.set_exit_key(" ")
        .register_key(" ", Msg::NoOp)
        .register_keys([(" ".into(), Msg::Quit)]);
    assert_eq!(o.exit_key, "space");
    assert_eq!(o.keys.len(), 1);
    assert!(o.has_key("space"));
    for (global, local) in [("space", " "), (" ", "space")] {
        let mut a = App::default();
        a.bind(global, "Global", Msg::NoOp).unwrap();
        let mut p = Page::new("Bad");
        p.bind_key(local, "Local", Msg::NoOp);
        assert!(a.add_page(p).unwrap_err().contains("space"));
    }
}
#[test]
fn dispatch_priority_and_binding_registry() {
    let mut a = recorder();
    let mut p = Page::new("One");
    p.bind_key("z", "Header", Msg::ToggleHeaderBorder);
    p.bind_key("b", "B", Msg::Custom("local".into()));
    a.bind("n", "Border", Msg::ToggleNavBorder).unwrap();
    a.add_page(p).unwrap();
    add(&mut a, "Two");
    assert!(!press(&mut a, "n").is_empty() && a.model.nav_border);
    assert_eq!(a.glow_key.as_deref(), Some("n"));
    press(&mut a, "z");
    assert_eq!(a.model.header_frame, Frame::Theme);
    press(&mut a, "b");
    assert_eq!(a.model.custom, ["local"]);
    a.bind("b", "Universal", Msg::Custom("global".into()))
        .unwrap();
    press(&mut a, "b");
    assert_eq!(a.model.custom, ["local", "global"]);
    assert_eq!(
        (a.bindings["b"].key.as_str(), a.bindings["b"].label.as_str()),
        ("b", "Universal")
    );
    assert!(matches!(&a.bindings["b"].message,Msg::Custom(v) if v=="global"));
    let mut copied = a.bindings.clone();
    copied.remove("q");
    assert!(a.bindings.contains_key("q"));
    let path = a.path().to_vec();
    assert!(press(&mut a, "w").is_empty());
    assert_eq!(a.path(), path);
    assert_eq!(a.glow_key.as_deref(), Some("b"));
    for k in ["2", "9", "0"] {
        press(&mut a, k);
        assert_eq!(a.model.active_page, 1)
    }
    assert!(press(&mut a, "z").is_empty());
    for k in ["ctrl+c", "ctrl+q"] {
        assert!(App::reserved(k));
        assert!(a
            .bind(k, "bad", Msg::NoOp)
            .unwrap_err()
            .contains("hardcoded"));
        assert_eq!(press(&mut a, k), [Command::Quit]);
    }
    assert!(!App::reserved("q"));
    assert_eq!(a.update(Msg::Quit, T), [Command::Quit]);
    assert!(a.update(Msg::NoOp, T).is_empty());
    let conflict = || {
        let mut p = Page::new("Bad");
        p.bind_key("b", "x", Msg::NoOp);
        p
    };
    assert!(a.add_page(conflict()).is_err());
    a.unbind("q").unbind("tab").unbind("b");
    assert!(!a.bindings.contains_key("q"));
    assert!(!a.bindings.contains_key("tab"));
    assert!(a.bindings.contains_key("shift+tab"));
    assert!(a.add_page(conflict()).is_ok());
}
#[test]
fn frame_footer_precedence_and_glow() {
    let mut a = App::default();
    let mut p = Page::new("Keys");
    for (k, l) in [
        ("x", "Xray"),
        ("a", "Alpha"),
        ("Enter", "Open"),
        ("↑/↓", "Move"),
        ("h", ""),
    ] {
        p.bind_key(k, l, Msg::NoOp);
    }
    p.add_footer_item("Esc", "Back");
    a.add_page(p).unwrap();
    assert_eq!(
        a.footer_line().to_string(),
        "↑/↓ Move • Enter Open • Esc Back • q Quit • a Alpha • x Xray"
    );
    a.bind("x", "Global", Msg::NoOp).unwrap();
    assert!(a.footer_line().to_string().ends_with("x Xray"));
    a.page_mut().unwrap().add_footer_item("x", "Manual");
    assert!(a.footer_line().to_string().ends_with("x Manual"));
    let key_style = |a: &App, k: &str| {
        a.footer_line()
            .spans
            .into_iter()
            .find(|s| s.content == k)
            .unwrap()
            .style
    };
    let plain = key_style(&a, "x");
    press(&mut a, "x");
    assert_ne!(key_style(&a, "x"), plain);
    assert_eq!(key_style(&a, "q"), plain);
    a.tick(a.glow_duration);
    assert_eq!(key_style(&a, "x"), plain);
    add(&mut a, "Two");
    a.select_page(1);
    assert_eq!(a.footer_line().to_string(), "q Quit • x Global");
    a.footer_separator = " / ".into();
    assert_eq!(a.footer_line().to_string(), "q Quit / x Global");
    a.unbind("q").unbind("x");
    a.page_mut().unwrap().bind_key("x", "", Msg::NoOp);
    assert_eq!(a.footer_line().to_string(), "Tab: Navigate • Ctrl+Q: Quit");
}
#[test]
fn defaults_and_model() {
    let mut a = App::default();
    let m = &a.model;
    assert_eq!(m.nav_mode, NavMode::Compact);
    assert_eq!(m.nav_position, NavPosition::Top);
    assert!(m.nav_auto_hide && m.nav_below_header && m.key_glow && m.focused && m.dark_background);
    assert!(
        !m.navigating
            && !m.nav_border
            && !m.content_border
            && !m.background_known
            && !m.follows_background
            && !m.report_focus
            && !m.key_disambiguation
            && !m.terminal_colors
    );
    assert_eq!((m.header_height, m.nav_height, m.footer_height), (1, 3, 3));
    assert_eq!((m.header_frame, m.footer_frame), (Frame::None, Frame::None));
    assert_eq!(m.theme.name(), "Dracula");
    assert_eq!(m.nav_timeout, Duration::from_secs(2));
    assert_eq!(m.tab_timeout, m.nav_timeout);
    assert_eq!(a.side_width, 20);
    assert_eq!(a.glow_duration, Duration::from_millis(300));
    assert_eq!(a.path(), [0]);
    assert!(
        a.breadcrumbs().is_empty() && a.root().is_none() && !a.has_content() && !a.has_sections()
    );
    assert!(m.custom.is_empty() && m.open_modals.is_empty());
    assert_eq!(m.overlay_count, 0);
    assert_eq!(m.active_page, 0);
    assert_eq!(m.progress, Progress::None);
    assert_eq!(m.progress_value, 0);
    assert_eq!(m.color_profile, ColorProfile::Unknown);
    assert!(m.title.is_empty());
    assert_eq!(m.mouse_mode, MouseMode::None);
    let addr = &a as *const App;
    a.update(Msg::NoOp, T);
    assert_eq!(&a as *const App, addr);
    assert_eq!(
        plain(&sized(&mut a, 84, 2))
            .lines()
            .next()
            .unwrap()
            .trim_end(),
        "No content. Use AddPage(), AddSection(), or SetRoot() to add content."
    );
    for k in ["tab", "left", "down", "enter", "9", "esc"] {
        press(&mut a, k);
    }
    assert_eq!(a.path(), [0]);
    assert_eq!(a.model.active_page, 0);
}

fn section(n: &str, names: &[&str]) -> Section<Vec<String>, String> {
    let mut s = Section::new(n);
    s.pages = names.iter().map(|&n| Page::new(n)).collect();
    s
}
fn tree() -> App {
    let mut a = App::default();
    let mut root = section("root", &["Settings", "Logs"]);
    let mut first = section("A", &["Deals", "Clearance"]);
    first.sections.push(section("Phones", &["p1", "p2"]));
    first.sections.push(section("PC", &["pc1"]));
    root.sections.push(first);
    root.sections.push(section("B", &["b1", "b2"]));
    a.set_root(Some(root)).unwrap();
    a
}
#[test]
fn content_tree_and_atomic_validation() {
    let mut a = App::default();
    assert!(a.page().is_none() && a.pages().is_empty() && a.section_at(50).is_none());
    let s = section("Empty", &[]);
    assert!(s.is_empty());
    assert_eq!((s.depth(), s.len()), (1, 0));
    a.add_section(s).unwrap();
    assert!(a.has_sections() && a.has_content());
    assert_eq!(a.path(), [0, 0]);
    assert!(a.page().is_none());
    assert!(plain(&sized(&mut a, 80, 12)).contains("No content"));
    add(&mut a, "Sibling");
    assert_eq!(a.path(), [0, 0]);
    assert_eq!(a.root().unwrap().len(), 2);
    a.navigate_root_item(1).unwrap();
    assert_eq!(a.page().unwrap().name, "Sibling");
    let make_bad = || {
        let mut s = section("bad", &[]);
        let mut nested = section("child", &["bad page"]);
        nested.pages[0].bind_key("q", "quit", Msg::NoOp);
        s.sections.push(nested);
        s
    };
    assert!(a.add_section(make_bad()).unwrap_err().contains("universal"));
    let path = a.path().to_vec();
    assert!(a.set_root(Some(make_bad())).is_err());
    assert_eq!(a.path(), path);
    let mut bad = Page::new("hardcoded");
    bad.bind_key("ctrl+c", "", Msg::NoOp);
    assert!(a.add_page(bad).unwrap_err().contains("hardcoded"));
    a.set_root(None).unwrap();
    assert_eq!(a.path(), [0]);
    assert!(!a.has_content());
    assert!(a.navigate(&[0]).is_err());
    let mut root = Section::new("old");
    root.name = "new".into();
    assert_eq!(root.name, "new");
    root.sections
        .extend([section("A", &["aa", "ab"]), section("B", &["ba"])]);
    root.pages.push(Page::new("root page"));
    assert_eq!(root.depth(), 2);
    assert_eq!(root.len(), 3);
    for (i, v) in ["A", "B", "root page"].iter().enumerate() {
        assert_eq!(root.name_at(i), Some(*v))
    }
    assert!(root.name_at(3).is_none());
    assert!(root.sections[0].sections.is_empty());
    a.set_root(Some(root)).unwrap();
    assert_eq!(a.path(), [0, 0]);
    assert_eq!(a.pages().len(), 2);
    a.navigate_root_item(1).unwrap();
    assert_eq!(a.pages()[0].name, "ba");
    a.enter_section(0, 0).unwrap();
    assert!(!a.breadcrumbs().is_empty());
    a.set_root(Some(section("flat", &["one", "two"]))).unwrap();
    assert_eq!(a.path(), [0]);
    assert!(a.breadcrumbs().is_empty());
    a.navigate(&[1]).unwrap();
    assert_eq!(a.page().unwrap().name, "two");
    a.set_root(None).unwrap();
    for mode in [
        NavMode::Expanded,
        NavMode::Path,
        NavMode::Compact,
        NavMode::Columns,
    ] {
        a.set_mode(mode);
        press(&mut a, "tab");
        press(&mut a, "esc");
    }
}
#[test]
fn paths_breadcrumbs_and_mixed_depth() {
    let mut a = tree();
    assert_eq!(a.depth(), 3);
    a.navigate(&[0, 2, 17]).unwrap();
    assert_eq!(a.path(), [0, 2, 0]);
    assert_eq!(a.page().unwrap().name, "Deals");
    assert_eq!(a.model.active_page, 0);
    assert_eq!(a.pages().len(), 2);
    press(&mut a, "2");
    assert_eq!(a.model.active_page, 1);
    assert_eq!(a.page().unwrap().name, "Clearance");
    press(&mut a, "9");
    assert_eq!(a.model.active_page, 1);
    a.update(Msg::NextPage, T);
    assert_eq!(a.page().unwrap().name, "Deals");
    a.update(Msg::PrevPage, T);
    assert_eq!(a.page().unwrap().name, "Clearance");
    let copy = a.path().to_vec();
    a.enter_section(1, 0).unwrap();
    assert_eq!(a.path(), [0, 0, 0]);
    assert_eq!(a.breadcrumbs()[0].path, copy);
    a.update(Msg::NextPage, T);
    assert_eq!(a.page().unwrap().name, "p2");
    a.nav_level = 2;
    a.enter_section(0, 1).unwrap();
    assert_eq!(a.path(), [1, 0, 0]);
    a.update(Msg::PopBreadcrumb(1), T);
    assert_eq!(a.path(), [0, 0, 1]);
    assert_eq!(a.breadcrumbs().len(), 1);
    let mut crumbs = a.breadcrumbs().to_vec();
    crumbs[0].path.fill(42);
    assert_ne!(a.breadcrumbs()[0].path, crumbs[0].path);
    let before = a.path().to_vec();
    for path in [&[3][..], &[9, 0, 0], &[0, 1, 5]] {
        assert!(a.navigate(path).is_err());
        assert_eq!(a.path(), before);
        assert_eq!(a.breadcrumbs().len(), 1)
    }
    for (l, i) in [(0, 9), (1, 22), (2, 0), (4, 0)] {
        assert!(a.enter_section(l, i).is_err());
        assert!(a.switch_section(l, i).is_err());
        assert_eq!(a.path(), before);
        assert_eq!(a.breadcrumbs().len(), 1)
    }
    assert!(a.pop_breadcrumb(2).is_err());
    a.nav_level = 2;
    a.pop_breadcrumb(0).unwrap();
    assert_eq!(a.path(), copy);
    assert_eq!(a.nav_level, 1);
    assert!(a.breadcrumbs().is_empty());
    a.update(Msg::EnterSection(1, 0), T);
    assert_eq!(a.page().unwrap().name, "p1");
    a.update(Msg::Path(vec![0, 1, 0]), T);
    assert_eq!(a.page().unwrap().name, "pc1");
    assert!(a.breadcrumbs().is_empty());
    a.navigate_root_item(1).unwrap();
    assert_eq!(a.page().unwrap().name, "b1");
    a.select_page(1);
    assert_eq!(a.page().unwrap().name, "b2");
    a.select_page(60);
    assert_eq!(a.model.active_page, 1);
    a.switch_section(0, 0).unwrap();
    assert_eq!(a.path(), [0, 0, 0]);
    a.update(Msg::Page(1), T);
    assert_eq!(a.model.active_page, 1);
    assert_eq!(a.current_section_index(2), 1);
    assert_eq!(a.current_section_index(90), 0);
    let mut path_copy = a.path().to_vec();
    path_copy.fill(42);
    assert_ne!(path_copy, a.path());
}
#[test]
fn compact_and_expanded_focus() {
    let mut a = tree();
    a.model.nav_auto_hide = false;
    a.navigate(&[0, 0, 1]).unwrap();
    press(&mut a, "tab");
    assert!(a.model.navigating);
    assert_eq!(a.focused_crumb, Some(0));
    assert_eq!(a.nav_level, 2);
    assert_eq!(a.page().unwrap().name, "p2");
    press(&mut a, "right");
    assert_eq!(a.focused_crumb, Some(1));
    press(&mut a, "right");
    assert_eq!(a.focused_crumb, None);
    assert_eq!(a.page().unwrap().name, "p1");
    press(&mut a, "left");
    press(&mut a, "enter");
    assert_eq!(a.nav_level, 1);
    press(&mut a, "enter");
    assert_eq!(a.nav_level, 2);
    assert_eq!(a.page().unwrap().name, "p1");
    for k in ["backspace", "up", "backspace"] {
        press(&mut a, k);
    }
    assert_eq!(a.nav_level, 0);
    press(&mut a, "down");
    assert_eq!(a.nav_level, 1);
    press(&mut a, "enter");
    assert_eq!(a.nav_level, 2);
    press(&mut a, "enter");
    assert!(!a.model.navigating);
    assert!(!a.nav_hidden);
    let top = plain(&sized(&mut a, 82, 16));
    for s in ["◂▸ move", "⏎ open", "⌫ back"] {
        assert!(top.contains(s));
    }
    a.set_mode(NavMode::Expanded);
    press(&mut a, "tab");
    press(&mut a, "up");
    assert_eq!(a.nav_level, 1);
    press(&mut a, "down");
    assert_eq!(a.nav_level, 2);
    press(&mut a, "down");
    assert_eq!(a.nav_level, 2);
    press(&mut a, "enter");
    assert!(a.model.navigating);
    press(&mut a, "esc");
    a.model.nav_height = 4;
    a.set_navigation_keys("n", "p");
    press(&mut a, "n");
    assert!(a.model.navigating);
    press(&mut a, "p");
    press(&mut a, "esc");
    assert!(plain(&sized(&mut a, 82, 16)).contains("N: nav mode"));
    a.set_position(NavPosition::Left);
    a.set_mode(NavMode::Expanded);
    assert_eq!(a.nav_level, 2);
    press(&mut a, "n");
    press(&mut a, "left");
    press(&mut a, "left");
    assert_eq!(a.nav_level, 0);
    press(&mut a, "down");
    assert_eq!(a.current_section_index(0), 1);
    press(&mut a, "right");
    assert_eq!(a.nav_level, 1);
    press(&mut a, "left");
    assert_eq!(a.nav_level, 0);
    press(&mut a, "esc");
    a.nav_level = 0;
    a.update(Msg::NextSection, T);
    assert_eq!(a.current_section_index(0), 2);
    a.update(Msg::PrevSection, T);
    assert_eq!(a.current_section_index(0), 1);
    press(&mut a, "ctrl+left");
    assert_eq!(a.current_section_index(0), 0);
    press(&mut a, "ctrl+right");
    assert_eq!(a.current_section_index(0), 1);
    a.update(Msg::ToggleAutoHide, T);
    press(&mut a, "n");
    assert!(!a.nav_hidden);
    press(&mut a, "esc");
    assert!(a.nav_hidden);
    assert_eq!(a.focused_crumb, None);
}

fn theme(name: &str) -> Rc<tuiframework::styles::Theme> {
    Rc::new(theme_by_name(name).unwrap().clone())
}
#[test]
fn terminal_reports_commands_and_stream() {
    let mut a = recorder();
    add(&mut a, "Terminal");
    let d = theme("Dracula");
    let g = theme("Gruvbox");
    a.update(Msg::Title("Parity console".into()), T);
    a.update(Msg::ToggleTerminalColors, T);
    a.update(Msg::ToggleReportFocus, T);
    a.on_event(Event::FocusLost, T);
    assert!(!a.model.focused);
    a.on_event(Event::FocusGained, T);
    assert!(a.model.focused);
    a.on_event(Event::FocusLost, T);
    a.update(Msg::ToggleReportFocus, T);
    assert!(a.model.focused);
    a.on_event(Event::FocusLost, T);
    assert!(a.model.focused);
    for m in [
        MouseMode::CellMotion,
        MouseMode::AllMotion,
        MouseMode::None,
        MouseMode::CellMotion,
    ] {
        a.update(Msg::MouseMode(m), T);
        assert_eq!(a.settings().mouse, m);
    }
    let mouse = Event::Mouse(MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 4,
        row: 3,
        modifiers: KeyModifiers::CONTROL,
    });
    a.on_event(mouse.clone(), T);
    assert_eq!(a.model.custom.last().unwrap(), &format!("{mouse:?}"));
    for p in [
        Progress::Indeterminate,
        Progress::Error,
        Progress::Warning,
        Progress::Normal,
    ] {
        a.update(Msg::Progress(p, 150), T);
        assert_eq!(a.settings().progress, Some((p, 100)))
    }
    a.update(Msg::Progress(Progress::None, 0), T);
    assert!(a.settings().progress.is_none());
    a.update(Msg::Progress(Progress::Normal, 48), T);
    a.update(Msg::ToggleReportFocus, T);
    a.bind("t", "Theme", Msg::Theme(g.clone())).unwrap();
    a.startup = vec![Command::RequestVersion];
    let init = a.init(T);
    assert!(init.contains(&Command::RequestVersion) && init.contains(&Command::RequestBackground));
    let mut out = Vec::new();
    let size = Rect::new(0, 0, 80, 20);
    tuiframework::terminal::run_stream(
        &mut a,
        &mut out,
        size,
        [
            Event::Key(key_press("t").unwrap()),
            Event::Resize(49, 13),
            Event::Key(key_press("q").unwrap()),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, e)| (Duration::from_millis(i as u64), e)),
        ColorProfile::TrueColor,
    )
    .unwrap();
    let bytes = String::from_utf8(out).unwrap();
    for s in [
        "\x1b[?1049h",
        "\x1b]2;Parity console\x07",
        "\x1b]2;\x07",
        "\x1b[?1004h",
        "\x1b[?1004l",
        "\x1b[?1002h",
        "\x1b[?1002l",
        "\x1b]9;4;1;48\x07",
        "\x1b]9;4;0\x07",
        "\x1b]110\x07",
        "\x1b]111\x07",
        "\x1b]11;?\x07",
        "\x1b[>0q",
        "\x1b[?1049l",
    ] {
        assert!(bytes.contains(s), "missing {s:?}");
    }
    for t in [d, g] {
        for (n, c) in [(10, t.palette.fg1), (11, t.palette.bg0)] {
            let seq = format!("\x1b]{n};{}\x07", tuiframework::styles::hex(c));
            assert!(bytes.contains(&seq), "missing {seq:?}");
        }
    }
    assert_eq!(a.model.color_profile, ColorProfile::TrueColor);
    assert_eq!(a.viewport, Rect::new(0, 0, 49, 13));
}
#[test]
fn themes_adaptive_and_cycle() {
    let mut a = recorder();
    let light = theme("Gruvbox");
    let dark = theme("Dracula");
    a.update(Msg::AdaptiveTheme(light.clone(), dark.clone()), T);
    assert!(a.model.follows_background);
    assert_eq!(a.model.theme.name(), dark.name());
    a.update(Msg::Background(false), T);
    assert!(a.model.background_known);
    assert!(!a.model.dark_background);
    assert_eq!(a.model.theme.name(), light.name());
    a.update(Msg::Background(true), T);
    assert_eq!(a.model.theme.name(), dark.name());
    a.update(Msg::Theme(light.clone()), T);
    assert!(!a.model.follows_background);
    a.update(Msg::Background(true), T);
    assert_eq!(a.model.theme.name(), light.name());
    a.model.content_background = Some(Color::Red);
    let cycle = vec![light.clone(), dark.clone()];
    for (delta, name) in [(1, dark.name()), (1, light.name()), (-1, dark.name())] {
        a.update(Msg::CycleTheme(cycle.clone(), delta), T);
        assert_eq!(a.model.theme.name(), name);
        assert_eq!(a.model.content_background, Some(a.model.theme.palette.bg0));
    }
    let mut other = (*light).clone();
    other.palette.name = "Other".into();
    a.update(Msg::Theme(Rc::new(other)), T);
    a.update(Msg::CycleTheme(cycle, 1), T);
    assert_eq!(a.model.theme.name(), light.name());
    a.update(Msg::CycleTheme(vec![], 1), T);
    assert_eq!(a.model.theme.name(), light.name());
    assert_eq!(a.model.theme.footer_key, light.footer_key);
    assert_eq!(a.model.theme.footer_value, light.footer_value);
    assert_eq!(a.model.theme.tab_active, light.tab_active);
}
#[test]
fn settings_and_generation_timers() {
    let mut a = tree();
    let sec = Duration::from_secs;
    let ms = Duration::from_millis;
    a.update(Msg::TogglePosition { left_width: 32 }, T);
    assert_eq!(
        (a.side_width, a.model.nav_position),
        (32, NavPosition::Left)
    );
    a.update(Msg::TogglePosition { left_width: 44 }, T);
    assert_eq!((a.side_width, a.model.nav_position), (32, NavPosition::Top));
    a.update(Msg::SetSideWidth(4), T);
    assert_eq!(a.side_width, 10);
    a.update(Msg::SetSideWidth(41), T);
    a.update(Msg::SetSideWidth(0), T);
    assert_eq!(a.side_width, 41);
    for n in [
        NavMode::Expanded,
        NavMode::Path,
        NavMode::Columns,
        NavMode::Compact,
    ] {
        a.update(Msg::CycleMode, T);
        assert_eq!(a.model.nav_mode, n)
    }
    a.focused_crumb = Some(0);
    a.nav_level = 0;
    a.update(Msg::SetMode(NavMode::Path), T);
    assert!(a.focused_crumb.is_none());
    assert_eq!(a.nav_level, 2);
    a.update(Msg::SetNavTimeout(sec(4)), T);
    a.update(Msg::SetTabTimeout(sec(3)), T);
    a.update(Msg::AdjustNavTimeout(500), T);
    a.update(Msg::AdjustTabTimeout(-500), T);
    assert_eq!(
        (a.model.nav_timeout, a.model.tab_timeout),
        (ms(4500), ms(2500))
    );
    a.update(Msg::AdjustNavTimeout(i64::MAX), T);
    a.update(Msg::AdjustTabTimeout(i64::MIN), T);
    assert_eq!(
        (a.model.nav_timeout, a.model.tab_timeout),
        (sec(30), ms(500))
    );
    a.update(Msg::SetNavTimeout(sec(3)), T);
    a.update(Msg::SetTabTimeout(sec(2)), T);
    assert!(a.init(T).contains(&Command::WakeAt(sec(3))));
    a.update(Msg::Key("tab".into()), sec(1));
    a.update(Msg::Key("tab".into()), ms(2300));
    a.tick(sec(3));
    assert!(a.model.navigating && !a.nav_hidden);
    a.tick(ms(4300));
    assert!(!a.model.navigating && !a.nav_hidden);
    a.tick(ms(5300));
    assert!(a.nav_hidden);
    a.update(Msg::ToggleAutoHide, sec(7));
    assert!(!a.model.nav_auto_hide && !a.nav_hidden);
    a.tick(sec(10));
    assert!(!a.nav_hidden);
    assert_eq!(
        a.update(Msg::ToggleAutoHide, sec(10)),
        [Command::WakeAt(sec(13))]
    );
    a.tick(sec(13));
    assert!(a.nav_hidden);
    a.bind("x", "X", Msg::ToggleContentBorder).unwrap();
    a.bind("y", "Y", Msg::ToggleNavBorder).unwrap();
    a.update(Msg::Key("x".into()), sec(14));
    a.update(Msg::Key("y".into()), ms(14100));
    a.tick(ms(14300));
    assert_eq!(a.glow_key.as_deref(), Some("y"));
    a.tick(ms(14400));
    assert!(a.glow_key.is_none());
    assert!(a.model.content_border && a.model.nav_border);
    a.update(Msg::ToggleKeyGlow, T);
    assert!(!a.model.key_glow);
    press(&mut a, "x");
    assert!(!a.model.content_border && a.glow_key.is_none());
    a.update(Msg::ToggleNavBelowHeader, T);
    assert!(!a.model.nav_below_header);
    for frame in [
        Frame::None,
        Frame::Theme,
        Frame::Double,
        Frame::Single,
        Frame::Fill,
    ] {
        a.update(Msg::SetHeaderFrame(frame), T);
        a.update(Msg::SetFooterFrame(frame), T);
        assert_eq!((a.model.header_frame, a.model.footer_frame), (frame, frame));
    }
    a.update(Msg::ToggleHeaderBorder, T);
    a.update(Msg::ToggleFooterBorder, T);
    assert_eq!(
        (a.model.header_frame, a.model.footer_frame),
        (Frame::None, Frame::None)
    );
    a.update(Msg::ToggleHeaderBorder, T);
    a.update(Msg::ToggleFooterBorder, T);
    assert_eq!(
        (a.model.header_frame, a.model.footer_frame),
        (Frame::Theme, Frame::Theme)
    );
    for (h, f) in [(0, 0), (2, 6), (5, 3)] {
        a.update(Msg::SetHeaderHeight(h), T);
        a.update(Msg::SetFooterHeight(f), T);
        assert_eq!((a.model.header_height, a.model.footer_height), (h, f));
    }
}

fn modal(title: &str, z: i32, blocking: bool) -> Overlay<Msg<String>> {
    let mut o = Overlay::modal();
    o.set_title(title)
        .set_exit_key("esc")
        .set_z_index(z)
        .set_blocking(blocking);
    o
}
#[test]
fn overlay_stack_validation_dispatch_and_order() {
    use tuiframework::overlays::OverlayError;
    let mut a = recorder();
    let mut page = Page::new("Main");
    page.bind_key("p", "Page", Msg::Custom("page".into()));
    a.add_page(page).unwrap();
    assert!(a.overlays().top().is_none());
    a.update(Msg::DismissOverlay, T);
    assert_eq!(a.show(Overlay::modal(), T), Err(OverlayError::NoExitKey));
    for k in ["ctrl+c", "ctrl+q"] {
        let mut o = modal("Invalid", 1, false);
        o.set_exit_key(k);
        assert_eq!(
            a.show(o, T),
            Err(OverlayError::KeyConflict {
                key: k.into(),
                exit: true
            })
        );
        let mut o = modal("Invalid", 1, false);
        o.register_key(k, Msg::NoOp);
        assert_eq!(
            a.show(o, T),
            Err(OverlayError::KeyConflict {
                key: k.into(),
                exit: false
            })
        );
    }
    let mut low = modal("Low", 4, true);
    low.register_key("l", Msg::Custom("low".into()));
    let one = a.show(low, T).unwrap();
    let mut top = modal("Top", 4, false);
    top.set_exit_key("x")
        .register_key("t", Msg::Custom("top".into()));
    let two = a.show(top, T).unwrap();
    let three = a.show(modal("Bottom", 1, false), T).unwrap();
    assert!(one < two && two < three);
    assert_eq!(a.overlays().ids().collect::<Vec<_>>(), [three, one, two]);
    assert_eq!(a.model.overlay_count, 3);
    assert_eq!(a.overlays().top().unwrap().title(), "Top");
    for k in ["t", "l", "p"] {
        press(&mut a, k);
    }
    assert_eq!(a.model.custom, ["top", "low"]);
    assert_eq!(press(&mut a, "ctrl+q"), [Command::Quit]);
    assert_eq!(press(&mut a, "ctrl+c"), [Command::Quit]);
    press(&mut a, "x");
    assert!(!a.has_overlay_id(two));
    press(&mut a, "p");
    assert_eq!(a.model.custom.len(), 2);
    press(&mut a, "esc");
    press(&mut a, "p");
    assert_eq!(a.model.custom.last().unwrap(), "page");
    let four = a.show(modal("High", 1000, false), T).unwrap();
    a.bring_to_front(three);
    assert_eq!(a.overlays().ids().collect::<Vec<_>>(), [four, three]);
    assert!(a.overlays().top().unwrap().z_index > 1000);
    a.bring_to_front(12345);
    assert_eq!(a.model.overlay_count, 2);
    a.update(Msg::DismissOverlay, T);
    assert!(!a.has_overlay_id(three));
    assert!(!a.hide_by_id(8888));
    assert!(a.hide_by_id(four));
    assert!(a.overlays().is_empty());
    for _ in 0..2 {
        a.show(modal("Bye", 0, false), T).unwrap();
    }
    a.update(Msg::ClearOverlays, T);
    assert!(a.overlays().top().is_none());
    assert_eq!(a.model.overlay_count, 0);
}
#[test]
fn timed_and_named_overlays() {
    let mut a = App::default();
    add(&mut a, "Main");
    let green = rgb24(0x009966);
    let custom = rgb24(0x123456);
    let toggle = |title: &str, border_color| Msg::ToggleModal {
        title: title.into(),
        content: format!("{title} body"),
        width: 65,
        height: 65,
        z: 10,
        exit_key: "esc".into(),
        border_color,
    };
    a.update(toggle("A", Some(green)), T);
    let id = a.model.open_modals["A"];
    let o = a.overlays().get(id).unwrap();
    assert_eq!(
        (
            o.title(),
            o.content(),
            o.z_index,
            o.size(),
            o.width_pct(),
            o.height_pct()
        ),
        ("A", "A body", 10, 65, 65, 65)
    );
    assert_eq!(o.style().border_style.fg, Some(green));
    assert!(!o.blocking);
    assert!(plain(&sized(&mut a, 80, 25)).contains("A body"));
    a.update(toggle("B", None), T);
    assert_eq!(
        a.overlays().top().unwrap().style().border_style.fg,
        Some(a.model.theme.modal_border_color)
    );
    a.update(Msg::BringToFront("A".into()), T);
    assert_eq!(a.overlays().top().unwrap().title(), "A");
    a.update(Msg::BringToFront("Missing".into()), T);
    assert_eq!(a.overlays().top().unwrap().title(), "A");
    let mut styled = modal("Styled", 7, true);
    let mut frame = styled.style().clone();
    frame.border_style = frame.border_style.fg(custom);
    styled.set_style(frame);
    let styl = a.show(styled, T).unwrap();
    let g = theme("Gruvbox");
    a.update(Msg::Theme(g.clone()), T);
    assert_eq!(
        a.overlays().get(styl).unwrap().style().border_style.fg,
        Some(custom)
    );
    assert_eq!(
        a.overlays().get(id).unwrap().style().border_style.fg,
        Some(green)
    );
    assert_eq!(
        a.overlays()
            .get(a.model.open_modals["B"])
            .unwrap()
            .style()
            .border_style
            .fg,
        Some(g.modal_border_color)
    );
    a.update(toggle("A", None), T);
    assert!(!a.model.open_modals.contains_key("A"));
    press(&mut a, "esc");
    assert!(a.model.open_modals.is_empty());
    a.update(Msg::ClearOverlays, T);
    a.model.open_modals.insert("stale".into(), 4567);
    a.update(
        Msg::ShowModal {
            title: "Confirm".into(),
            content: "Continue?".into(),
            size: 40,
            z: 99,
        },
        T,
    );
    assert!(a.model.open_modals.is_empty());
    let o = a.overlays().top().unwrap();
    assert_eq!(
        (o.title(), o.content(), o.size(), o.z_index),
        ("Confirm", "Continue?", 40, 99)
    );
    assert!(o.blocking);
    let rendered = plain(&sized(&mut a, 80, 25));
    assert!(rendered.contains("Confirm") && rendered.contains("Continue?"));
    a.update(Msg::DismissOverlay, T);
    let mut stay = tuiframework::overlays::notification("stay", Level::Info);
    stay.set_timeout(T);
    let keep = a.show(stay, T).unwrap();
    assert!(a.next_deadline().is_none());
    let mut timed = tuiframework::overlays::notification("expires", Level::Warning);
    timed.set_timeout(Duration::from_millis(77));
    let id = a.show(timed, T).unwrap();
    a.tick(Duration::from_millis(76));
    assert!(a.has_overlay_id(id));
    a.tick(Duration::from_millis(77));
    assert!(!a.has_overlay_id(id) && a.has_overlay_id(keep));
    assert!(a.overlays().top().unwrap().content().contains("stay"));
    let cmd = a.update(Msg::Notify("error".into(), Level::Error, 80), T);
    assert!(matches!(cmd.as_slice(), [Command::WakeAt(_)]));
    let o = a.overlays().top().unwrap();
    assert_eq!(
        (o.message(), o.level(), o.z_index),
        (Some("error"), Some(Level::Error), 80)
    );
    a.update(Msg::ClearOverlays, T);
    assert_eq!(a.model.overlay_count, 0);
}

#[test]
fn options_handlers_and_typed_custom_values() {
    use tuiframework::{
        ratatui::style::{Modifier, Style},
        styles::Border,
        tabapp::CustomValues,
    };
    let mut m = Model::new(CustomValues::new());
    m.set_custom("s", String::from("text"))
        .set_custom("n", 41_i32)
        .set_custom("b", true);
    assert_eq!(
        m.get_custom::<String>("s").map(String::as_str),
        Some("text")
    );
    assert_eq!(m.get_custom::<i32>("n"), Some(&41));
    assert_eq!(m.get_custom::<bool>("b"), Some(&true));
    assert!(m.get_custom::<String>("b").is_none());
    assert!(!m.get_custom::<bool>("s").copied().unwrap_or_default());
    assert_eq!(
        m.get_custom::<i32>("missing").copied().unwrap_or_default(),
        0
    );
    let mut a = App::default();
    a.on_message_result(|m, msg| {
        let keep = match msg {
            Msg::Custom(s) => {
                m.custom.push(s.clone());
                s == "yes"
            }
            Msg::Focus(_) => {
                m.custom.push(format!("focused={}", m.focused));
                false
            }
            _ => false,
        };
        (keep, vec![Command::RequestVersion])
    });
    assert!(a.update(Msg::Custom("no".into()), T).is_empty());
    assert_eq!(
        a.update(Msg::Custom("yes".into()), T),
        [Command::RequestVersion]
    );
    a.model.report_focus = true;
    assert_eq!(a.update(Msg::Focus(false), T), [Command::RequestVersion]);
    assert_eq!(a.model.custom, ["no", "yes", "focused=false"]);
    assert!(App::default()
        .update(Msg::Custom("other".into()), T)
        .is_empty());
    let mut a = tree();
    a.set_position(NavPosition::Left);
    a.set_mode(NavMode::Path);
    a.model.nav_auto_hide = false;
    a.model.nav_timeout = Duration::from_secs(5);
    a.model.tab_timeout = Duration::from_secs(4);
    a.side_width = 22;
    a.set_header(|g, _| {
        g.push(
            tuiframework::layout::Row::new()
                .cell(tuiframework::layout::Cell::new(1, 1).text("Header")),
        );
    });
    a.model.header_height = 2;
    a.model.nav_height = 4;
    a.model.footer_height = 2;
    a.model.nav_below_header = false;
    a.model.header_frame = Frame::Theme;
    a.model.nav_border = true;
    a.model.footer_frame = Frame::Theme;
    a.model.content_border = true;
    a.model.key_glow = false;
    a.glow_duration = Duration::from_secs(1);
    a.model.content_background = Some(Color::Green);
    let bold = Style::new().fg(Color::Red).add_modifier(Modifier::BOLD);
    let italic = Style::new().fg(Color::Blue).add_modifier(Modifier::ITALIC);
    let theme = &mut a.model.theme;
    theme.tab_inactive.text = bold;
    theme.tab_active.text = italic;
    theme.footer_key = bold;
    theme.footer_value = italic;
    theme.footer_glow = Style::new().fg(Color::Green);
    theme.footer = italic;
    theme.nav_bar_border = Border::Double;
    theme.content_border = Border::Thick;
    theme.footer_border = Border::Plain;
    theme.nav_bar_border_color = Color::Red;
    theme.content_border_color = Color::Blue;
    theme.footer_border_color = Color::Green;
    assert_eq!(
        (theme.tab_inactive.text, theme.tab_active.text, theme.footer),
        (bold, italic, italic)
    );
    assert_eq!(
        (theme.footer_key, theme.footer_value, theme.footer_glow.fg),
        (bold, italic, Some(Color::Green))
    );
    assert_eq!(
        theme.tab_selected_muted,
        theme_by_name("Dracula").unwrap().tab_selected_muted
    );
    assert_eq!(
        (
            theme.nav_bar_border,
            theme.content_border,
            theme.footer_border
        ),
        (Border::Double, Border::Thick, Border::Plain)
    );
    assert_eq!(
        (
            theme.nav_bar_border_color,
            theme.content_border_color,
            theme.footer_border_color
        ),
        (Color::Red, Color::Blue, Color::Green)
    );
    assert_eq!(
        (
            a.model.header_height,
            a.model.nav_height,
            a.model.footer_height
        ),
        (2, 4, 2)
    );
    assert!(a.model.header_frame.bordered() && a.model.footer_frame.bordered());
    assert!(
        a.model.content_border
            && a.model.nav_border
            && !a.model.key_glow
            && !a.model.nav_below_header
            && !a.model.nav_auto_hide
    );
    assert_eq!(
        (a.model.nav_position, a.model.nav_mode, a.side_width),
        (NavPosition::Left, NavMode::Path, 22)
    );
    assert!(a.header.is_some());
    assert_eq!(
        (a.model.nav_timeout, a.model.tab_timeout, a.glow_duration),
        (
            Duration::from_secs(5),
            Duration::from_secs(4),
            Duration::from_secs(1)
        )
    );
    assert_eq!(a.model.content_background, Some(Color::Green));
    assert!(plain(&sized(&mut a, 80, 24)).contains("Header"));
    for (v, n, b) in [
        (Frame::None, "None", false),
        (Frame::Theme, "Theme", true),
        (Frame::Single, "Single", true),
        (Frame::Double, "Double", true),
        (Frame::Fill, "Fill", false),
    ] {
        assert_eq!(v.to_string(), n);
        assert_eq!(v.bordered(), b);
    }
    for (n, v) in [
        ("Compact", NavMode::Compact),
        ("Columns", NavMode::Columns),
        ("Expanded", NavMode::Expanded),
        ("Path", NavMode::Path),
    ] {
        assert_eq!(v.to_string(), n)
    }
    a.enter_section(1, 1).unwrap();
    let c = &a.breadcrumbs()[0];
    assert_eq!(c.level, 1);
    assert_eq!(c.section_index(), Some(c.path[1]));
    assert_eq!(c.page_index(), c.path.last().copied());
}
#[test]
fn border_gradients_page_overrides_and_frame_bounds() {
    use std::collections::HashSet;
    use tuiframework::{
        layout::{Cell, Row},
        styles::Border,
    };
    let mut a = App::default();
    let mut p = Page::new("Body");
    p.set_content(|g, _, _, _| {
        g.push(Row::new().cell(Cell::new(1, 1).text("Body content")));
    });
    a.add_page(p).unwrap();
    a.set_header(|g, _| {
        g.push(Row::new().cell(Cell::new(1, 1).text("Heading")));
    });
    a.model.nav_auto_hide = false;
    let colors =
        |b: &Buffer, y: u16| -> HashSet<_> { (0..b.area.width).map(|x| b[(x, y)].fg).collect() };
    let blend = [rgb24(0xff0000), rgb24(0x00ff00), rgb24(0x0000ff)];
    a.model.content_border = true;
    a.set_border_blend(&blend);
    let b = sized(&mut a, 80, 24);
    assert!(colors(&b, 4).len() >= 3);
    a.set_border_blend(&blend[..1]);
    assert!(a.model.theme.border_blend.is_empty());
    assert_eq!(colors(&sized(&mut a, 80, 24), 4).len(), 1);
    a.set_border_blend(&blend);
    a.page_mut()
        .unwrap()
        .set_border_color(Color::Cyan)
        .set_border_style(Border::Double);
    let b = sized(&mut a, 80, 24);
    assert_eq!(b[(0, 4)].symbol(), "╔");
    assert_eq!(colors(&b, 4), HashSet::from([Color::Cyan]));
    a.model.content_background = Some(rgb24(0x456789));
    assert_eq!(b[(75, 8)].bg, a.model.theme.palette.bg0);
    let b = sized(&mut a, 80, 24);
    assert_eq!(b[(75, 8)].bg, rgb24(0x456789));
    a.model.nav_border = true;
    for pos in [NavPosition::Top, NavPosition::Left] {
        a.set_position(pos);
        a.set_border_blend(&blend);
        let b = sized(&mut a, 80, 24);
        let width = if pos == NavPosition::Top {
            80
        } else {
            a.side_width
        };
        let y = 1;
        let c: HashSet<_> = (0..width).map(|x| b[(x, y)].fg).collect();
        assert!(c.len() >= 3);
    }
    let mut m = modal("Title", 0, true);
    a.set_border_blend(&blend);
    let id = a.show(m.clone(), T).unwrap();
    assert_eq!(a.overlays().get(id).unwrap().style().border_blend, blend);
    a.hide_by_id(id);
    m.set_border_color(Color::Red);
    let id = a.show(m, T).unwrap();
    assert!(a
        .overlays()
        .get(id)
        .unwrap()
        .style()
        .border_blend
        .is_empty());
    a.hide_by_id(id);
    a.set_position(NavPosition::Top);
    a.model.nav_border = false;
    a.model.content_border = false;
    a.model.nav_height = 1;
    a.model.header_height = 1;
    a.model.footer_height = 1;
    a.model.nav_below_header = true;
    let b = sized(&mut a, 50, 12);
    let rows = plain(&b);
    let lines = rows.lines().collect::<Vec<_>>();
    assert!(
        lines[0].contains("Heading")
            && lines[1].contains("Body")
            && lines[2].contains("Body content")
            && lines[11].contains("q Quit")
    );
    assert!(b.content.iter().all(|c| c.bg != Color::Reset));
    a.model.nav_below_header = false;
    let b = sized(&mut a, 50, 12);
    let s = plain(&b);
    assert!(s.lines().nth(1).unwrap().contains("Heading"));
    a.model.nav_auto_hide = true;
    a.nav_hidden = true;
    assert!(plain(&sized(&mut a, 50, 12))
        .lines()
        .next()
        .unwrap()
        .contains("Heading"));
    for (f, corner) in [
        (Frame::Single, "┌"),
        (Frame::Double, "╔"),
        (
            Frame::Theme,
            a.model.theme.content_border.symbols().top_left,
        ),
    ] {
        a.model.header_frame = f;
        a.model.footer_frame = f;
        let b = sized(&mut a, 50, 12);
        assert_eq!(b[(0, 0)].symbol(), corner);
        assert_eq!(
            b[(0, 9)].symbol(),
            if f == Frame::Theme {
                a.model.theme.footer_border.symbols().top_left
            } else {
                corner
            }
        );
        let s = plain(&b);
        assert!(s.lines().nth(1).unwrap().contains("Heading"));
        assert!(s.lines().nth(10).unwrap().contains("q Quit"));
    }
    a.model.footer_height = 0;
    a.model.header_height = 0;
    let s = plain(&sized(&mut a, 50, 12));
    assert!(!s.contains("Heading") && !s.contains("q Quit"));
    for (w, h) in [(0, 0), (0, 2), (1, 1), (2, 0), (2, 3), (99, 1)] {
        let b = sized(&mut a, w, h);
        assert_eq!(b.content.len(), usize::from(w) * usize::from(h));
    }
}

fn cell_pos(b: &Buffer, name: &str) -> (u16, u16) {
    (0..b.area.height)
        .find_map(|y| {
            (0..b.area.width)
                .find(|&x| {
                    name.chars().enumerate().all(|(i, ch)| {
                        x as usize + i < usize::from(b.area.width)
                            && b[(x + i as u16, y)].symbol() == ch.to_string()
                    })
                })
                .map(|x| (x, y))
        })
        .unwrap_or_else(|| panic!("missing {name:?} in:\n{}", plain(b)))
}
#[test]
fn navigation_cells_and_sparse_columns() {
    use tuiframework::ratatui::widgets::Padding;
    let mut a = App::default();
    for n in ["One", "Two", "Three"] {
        add(&mut a, n)
    }
    a.select_page(1);
    let b = sized(&mut a, 95, 25);
    for (n, active) in [("One", false), ("Two", true), ("Three", false)] {
        let p = cell_pos(&b, n);
        assert_eq!(p.1, 0);
        assert_eq!(
            Some(b[p].fg),
            if active {
                a.model.theme.tab_active.text.fg
            } else {
                a.model.theme.tab_inactive.text.fg
            }
        );
    }
    let mut a = tree();
    a.navigate(&[0, 0, 1]).unwrap();
    a.set_mode(NavMode::Compact);
    let b = sized(&mut a, 95, 25);
    for n in ["▴ A", "▴ Phones", "p1", "p2", "⌫ back"] {
        cell_pos(&b, n);
    }
    press(&mut a, "tab");
    let b = sized(&mut a, 95, 25);
    assert!(a.focused_crumb.is_some());
    let n = if a.focused_crumb == Some(0) {
        "▴ A"
    } else {
        "▴ Phones"
    };
    assert_eq!(
        Some(b[cell_pos(&b, n)].fg),
        a.model.theme.tab_active.text.fg
    );
    let mut a = tree();
    a.model.nav_height = 6;
    a.set_mode(NavMode::Expanded);
    let b = sized(&mut a, 95, 25);
    assert_eq!(cell_pos(&b, "p1").1, 2);
    press(&mut a, "tab");
    let b = sized(&mut a, 95, 25);
    assert_eq!(cell_pos(&b, "▸").1, 2);
    press(&mut a, "up");
    press(&mut a, "up");
    let b = sized(&mut a, 95, 25);
    assert_eq!(cell_pos(&b, "▸").1, 0);
    assert!(!plain(&b).contains("p1"));
    a.navigate(&[2, 0, 0]).unwrap();
    a.model.navigating = false;
    let b = sized(&mut a, 95, 25);
    assert_eq!(cell_pos(&b, "Settings").1, 0);
    assert_eq!(cell_pos(&b, "nav mode").1, 1);
    a.navigate(&[0, 0, 1]).unwrap();
    a.set_mode(NavMode::Path);
    let b = sized(&mut a, 95, 25);
    let line = plain(&b)
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(line, "A › Phones › p2");
    press(&mut a, "tab");
    let b = sized(&mut a, 95, 25);
    assert_eq!(cell_pos(&b, "p1").1, 0);
    let row = plain(&b).lines().nth(1).unwrap().to_owned();
    assert_eq!(row.trim(), "p1");
    let deep = row.find("p1").unwrap();
    press(&mut a, "left");
    let b = sized(&mut a, 95, 25);
    assert!(plain(&b).lines().nth(1).unwrap().find("▾ Phones").unwrap() < deep);
    a.nav_level = usize::MAX;
    let b = sized(&mut a, 95, 25);
    assert_eq!(plain(&b).lines().nth(1).unwrap().trim(), "p1");
    a.set_mode(NavMode::Columns);
    let b = sized(&mut a, 100, 25);
    let seps = |b: &Buffer, y| {
        (0..b.area.width)
            .filter(|x| b[(*x, y)].symbol() == "│")
            .collect::<Vec<_>>()
    };
    assert_eq!(seps(&b, 0).len(), 2);
    assert_eq!(seps(&b, 0), seps(&b, 3));
    let before = seps(&b, 0)[0];
    a.model.theme.tab_active.padding = Padding::horizontal(6);
    let b = sized(&mut a, 100, 25);
    let after = seps(&b, 0)[0];
    assert_eq!(after - before, 8);
    a.navigate(&[2, 0, 0]).unwrap();
    let b = sized(&mut a, 100, 25);
    assert!(seps(&b, 0).is_empty());
    for mode in [NavMode::Compact, NavMode::Expanded, NavMode::Columns] {
        let mut a = tree();
        a.side_width = 34;
        a.set_position(NavPosition::Left);
        a.set_mode(mode);
        let b = sized(&mut a, 95, 44);
        if mode == NavMode::Compact {
            assert!(plain(&b).contains("◂ A"));
            assert!(!plain(&b).contains("▸ B"));
        } else {
            let shift = cell_pos(&b, "▸ Phones").0 - cell_pos(&b, "▸ A").0;
            assert_eq!(shift, 2);
            assert!(!plain(&b).contains("pc1"));
        }
        assert!(plain(&b).contains("p1"));
        press(&mut a, "tab");
        press(&mut a, "left");
        let b = sized(&mut a, 95, 44);
        assert!(!plain(&b).contains("p1"));
    }
    let mut a = App::default();
    a.add_section(section("Café Très Longue Section", &["Página Larga Çà"]))
        .unwrap();
    a.set_position(NavPosition::Left);
    a.side_width = 10;
    let b = sized(&mut a, 50, 30);
    assert!(plain(&b).contains('…'));
    assert!(!plain(&b).contains("Café Très Longue Section"));
}

#[test]
fn navigation_transactions_and_builder_errors() {
    let bad = || {
        let mut p = Page::new("Child");
        p.bind_key("q", "Conflicts", Msg::Quit);
        p
    };
    let bad_section = || {
        let mut s = section("Bad", &[]);
        s.pages.push(bad());
        s
    };
    for op in 0..4 {
        let failed = std::panic::catch_unwind(|| {
            let mut a = App::default();
            match op {
                0 => a.set_root(Some(bad_section())).unwrap(),
                1 => a.add_section(bad_section()).unwrap(),
                2 => a.add_page(bad()).unwrap(),
                _ => a.bind("ctrl+q", "Forbidden", Msg::NoOp).unwrap(),
            }
        });
        assert!(failed.is_err());
    }
    let mut a = App::default();
    a.add_section(section("A", &["a1", "a2"])).unwrap();
    a.add_section(section("B", &["b1"])).unwrap();
    add(&mut a, "Settings");
    assert!(a.add_page(bad()).unwrap_err().contains("universal"));
    a.set_mode(NavMode::Expanded);
    press(&mut a, "tab");
    assert_eq!(a.page().unwrap().name, "a2");
    press(&mut a, "shift+tab");
    press(&mut a, "shift+tab");
    assert_eq!(a.model.active_page, 1);
    press(&mut a, "up");
    press(&mut a, "right");
    assert_eq!(a.path(), [1, 0]);
    press(&mut a, "left");
    press(&mut a, "left");
    assert_eq!(a.path(), [2, 0]);
    assert!(a.section_at(1).is_none());
    press(&mut a, "right");
    assert_eq!(a.path(), [0, 0]);
    press(&mut a, "down");
    press(&mut a, "down");
    assert_eq!(a.nav_level, 1);
    press(&mut a, "up");
    press(&mut a, "up");
    assert_eq!(a.nav_level, 0);
    a.update(Msg::Page(1), T);
    a.update(Msg::NextPage, T);
    assert_eq!(a.page().unwrap().name, "a1");
    a.update(Msg::PrevPage, T);
    assert_eq!(a.page().unwrap().name, "a2");
    a.update(Msg::NextSection, T);
    assert_eq!(a.path(), [1, 0]);
    a.update(Msg::PrevSection, T);
    a.update(Msg::PrevSection, T);
    assert_eq!(a.path(), [2, 0]);
    a.update(Msg::Path(vec![0, 1]), T);
    a.update(Msg::NextSection, T);
    a.update(Msg::PrevSection, T);
    assert_eq!(a.path(), [0, 1]);
    a.update(Msg::EnterSection(0, 1), T);
    a.update(Msg::EnterSection(3, 0), T);
    a.update(Msg::PopBreadcrumb(4), T);
    assert_eq!(a.path(), [1, 0]);
    assert_eq!(a.breadcrumbs().len(), 1);
    a.update(Msg::PopBreadcrumb(0), T);
    assert_eq!(a.path(), [0, 1]);
    assert!(a.breadcrumbs().is_empty());
    a.nav_level = usize::MAX;
    for k in ["left", "right", "tab"] {
        press(&mut a, k);
    }
    assert_eq!(a.path(), [0, 1]);
    assert!(a.section_at(usize::MAX).is_none());
    assert_eq!(a.section_at(0).unwrap().len(), 3);
    assert_eq!(a.section_at(1).unwrap().len(), 2);
    assert_eq!(a.section_at(0).unwrap().name_at(3), None);
    assert!(a.switch_section(usize::MAX, 0).is_err());
    let mut e = App::default();
    e.add_section(section("Empty", &[])).unwrap();
    e.set_mode(NavMode::Expanded);
    press(&mut e, "tab");
    assert!(e.model.navigating && e.page().is_none());
    assert_eq!(e.path(), [0, 0]);
    let mut a = App::default();
    add(&mut a, "One");
    add(&mut a, "Two");
    press(&mut a, "tab");
    assert_eq!(a.model.active_page, 1);
    assert!(a.model.navigating);
    press(&mut a, "esc");
    assert!(!a.model.navigating);
    let mut a = tree();
    a.navigate(&[0, 0, 1]).unwrap();
    assert_eq!(a.depth(), 3);
    assert_eq!(a.model.active_page, 1);
    a.set_mode(NavMode::Compact);
    a.navigate(&[0, 0, 0]).unwrap();
    press(&mut a, "tab");
    press(&mut a, "left");
    press(&mut a, "left");
    assert_eq!(a.focused_crumb, Some(1));
    assert_eq!(a.path(), [0, 0, 0]);
}
#[test]
fn filled_bands_footer_clipping_and_layers() {
    use tuiframework::{
        layout::{Cell, Row},
        overlays::Position,
        ratatui::style::{Modifier, Style},
    };
    let mut a = App::default();
    let mut p = Page::new("Only");
    p.bind_key("r", "Refresh", Msg::NoOp);
    a.add_page(p).unwrap();
    a.set_header(|g, m| {
        g.push(Row::new().cell(Cell::new(1, 1).text("TITLE").style(m.theme.header_fill)));
    });
    a.model.header_frame = Frame::Fill;
    a.model.footer_frame = Frame::Fill;
    a.model.header_height = 2;
    a.model.footer_height = 1;
    for t in ["Dracula", "Nord"] {
        a.update(Msg::Theme(theme(t)), T);
        let b = sized(&mut a, 60, 12);
        let t = &a.model.theme;
        assert_eq!(cell_pos(&b, "TITLE"), (1, 0));
        assert_eq!(Some(b[(1, 0)].fg), t.header_fill.fg);
        for x in 0..60 {
            for y in [0, 1] {
                assert_eq!(Some(b[(x, y)].bg), t.header_fill.bg)
            }
            assert_eq!(Some(b[(x, 11)].bg), t.footer_fill.bg);
        }
        let q = cell_pos(&b, "q Quit");
        assert!(b[q].modifier.contains(Modifier::BOLD));
        assert_eq!(Some(b[q].fg), t.footer_fill.fg);
    }
    press(&mut a, "r");
    let b = sized(&mut a, 60, 12);
    assert_eq!(b[cell_pos(&b, "r Refresh")].bg, a.model.theme.palette.bg0);
    a.unbind("q");
    a.page_mut().unwrap().unbind_key("r");
    a.model.theme.footer = a
        .model
        .theme
        .footer
        .fg(Color::Red)
        .add_modifier(Modifier::BOLD);
    let b = sized(&mut a, 60, 12);
    let (textx, texty) = cell_pos(&b, "Tab: Navigate");
    assert!(b[(textx, texty)].modifier.contains(Modifier::BOLD));
    for x in textx..textx + 13 {
        assert_eq!(Some(b[(x, texty)].fg), a.model.theme.footer_fill.fg);
    }
    a.model.footer_frame = Frame::None;
    for (k, l) in [
        ("a", "alpha"),
        ("b", "bravo"),
        ("c", "charlie"),
        ("d", "delta"),
        ("z", "zulu"),
    ] {
        a.page_mut().unwrap().bind_key(k, l, Msg::NoOp);
    }
    let b = sized(&mut a, 23, 12);
    let bottom = plain(&b).lines().last().unwrap().to_owned();
    assert!(bottom.contains("zulu") && !bottom.contains("alpha"));
    a.model.footer_height = 4;
    let b = sized(&mut a, 23, 12);
    assert_eq!(cell_pos(&b, "zulu").1, 11);
    a.set_position(NavPosition::Left);
    a.side_width = 10;
    a.model.nav_height = 40;
    let b = sized(&mut a, 23, 12);
    assert_eq!(cell_pos(&b, "zulu").1, 11);
    for pos in [Position::Center, Position::TopLeft, Position::BottomRight] {
        for color in [None, Some(Color::Green)] {
            let mut a = App::default();
            add(&mut a, "Base");
            let old = sized(&mut a, 80, 24);
            let mut o = Overlay::new();
            o.set_exit_key("esc")
                .set_content("\x1b[31mx\x1b[0m          \x1b[31my\x1b[0m")
                .set_width(20)
                .set_height(5)
                .set_position(pos);
            let mut style = o.style().clone();
            style.text = Style::default();
            if let Some(c) = color {
                style.text = style.text.bg(c);
            }
            o.set_style(style);
            let id = a.show(o, T).unwrap();
            let mut manual = old.clone();
            let r = a.overlays().get(id).unwrap().render(
                old.area,
                &mut manual,
                a.model.theme.palette.bg0,
            );
            let b = sized(&mut a, 80, 24);
            assert_eq!(b, manual);
            let expected = color.unwrap_or(a.model.theme.palette.bg0);
            for y in 0..24 {
                for x in 0..80 {
                    if r.contains((x, y).into()) {
                        assert_eq!(b[(x, y)].bg, expected);
                    } else {
                        assert_eq!(old[(x, y)], b[(x, y)]);
                    }
                }
            }
        }
    }
    let mut a = App::default();
    add(&mut a, "Base");
    let mut first = modal("Low", 1, false);
    first.set_width(32).set_height(8).set_content("LOW LAYER");
    let low = a.show(first, T).unwrap();
    let mut second = modal("High", 4, false);
    second.set_width(32).set_height(8).set_content("HIGH LAYER");
    let high = a.show(second, T).unwrap();
    let b = sized(&mut a, 80, 24);
    assert!(plain(&b).contains("HIGH LAYER") && !plain(&b).contains("LOW LAYER"));
    assert!(!a.hide_by_id(10000));
    assert!(a.has_overlay_id(high));
    a.bring_to_front(low);
    assert!(plain(&sized(&mut a, 80, 24)).contains("LOW LAYER"));
    for f in [Frame::Single, Frame::Double, Frame::Fill] {
        let mut app = App::default();
        add(&mut app, "Bare");
        app.model.header_frame = f;
        app.model.footer_frame = f;
        let area = app.viewport;
        assert!(area.is_empty());
        app.render(area, &mut Buffer::empty(area));
    }
}
#[cfg(unix)]
#[test]
fn no_controlling_terminal_returns_error() {
    const FLAG: &str = "ALBIREO_TTY_ERROR_PROBE";
    if std::env::var_os(FLAG).is_some() {
        assert!(tuiframework::terminal::run(&mut App::default()).is_err());
        return;
    }
    let runner = std::env::current_exe().unwrap();
    let result=std::process::Command::new("python3").arg("-c").arg("import subprocess, sys; p=subprocess.run([sys.argv[1],'--exact','no_controlling_terminal_returns_error'],stdin=subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True,timeout=5); sys.stdout.buffer.write(p.stdout); sys.exit(p.returncode)").arg(runner).env(FLAG,"1").output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
}

#[test]
fn synthesized_keys_and_band_alignment() {
    use tuiframework::terminal::key_message;
    let mut a = recorder();
    add(&mut a, "Keys");
    for k in [" ", "A", "ctrl+c", "héllo", "turbo+x"] {
        let msg = key_message::<String>(k);
        let Msg::Key(name) = msg else { panic!("key") };
        let expect = match k {
            " " => "space",
            "turbo+x" => "x",
            other => other,
        };
        assert_eq!(name, expect);
    }
    assert_eq!(key_press(" ").unwrap().code, KeyCode::Char(' '));
    assert_eq!(key_press("A").unwrap().modifiers, KeyModifiers::SHIFT);
    assert_eq!(key_press("ctrl+c").unwrap().code, KeyCode::Char('c'));
    a.bind("héllo", "Input", Msg::Custom("text".into()))
        .unwrap();
    a.update(key_message("héllo"), T);
    assert_eq!(a.model.custom, ["text"]);
    a.set_mode(NavMode::Expanded);
    a.model.footer_height = 0;
    for h in [0, 1, 2, 4] {
        a.model.nav_height = h;
        let b = sized(&mut a, 90, 12);
        let text = plain(&b);
        assert_eq!(
            text.lines().take(h.into()).any(|s| s.contains("Keys")),
            h >= 1
        );
        assert_eq!(
            text.lines().take(h.into()).any(|s| s.contains("nav mode")),
            h >= 2
        );
        if h == 4 {
            assert!(text.lines().nth(3).unwrap().trim().is_empty());
        }
    }
    a.model.footer_height = 3;
    let b = sized(&mut a, 90, 12);
    assert_eq!(cell_pos(&b, "q Quit").1, 11);
    assert!(plain(&b).lines().nth(10).unwrap().trim().is_empty());
}
