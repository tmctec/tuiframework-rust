use std::{io, rc::Rc, time::Duration};
use tuiframework::{
    crossterm::event::Event,
    layout::{Cell, FlexBox, Rect, Row},
    overlays::{Level, Overlay},
    page::Page,
    ratatui::buffer::Buffer,
    styles::{all_themes, counterpart, Theme},
    tabapp::{
        AppPage, ColorProfile, Command, Frame, Model, Msg, NavMode, NavPosition, Progress, Section,
        TabApp,
    },
    terminal::{self, Application, Settings},
};
mod fields;
mod help;
mod pages;
mod settings;
mod theme;
#[derive(Copy, Clone, Debug)]
enum Action {
    Settings,
    Close,
    Row(i32),
    Adjust(i32),
    Reset,
    Theme(i32),
    Fake,
    Cyberpunk,
    Notify,
    Modal(usize),
    Stack,
    Front,
    Clear,
    Progress,
    Copy,
    Move(i8, i8),
}
struct State {
    pending: Vec<Action>,
    themes: Vec<Rc<Theme>>,
    fake: usize,
    cursor: (i8, i8),
    level: usize,
    setting: usize,
    terminal: Option<String>,
}
impl State {
    fn theme_index(&self, t: &Theme) -> usize {
        self.themes
            .iter()
            .position(|v| v.name() == t.name())
            .unwrap_or(0)
    }
}
struct Demo {
    app: TabApp<State, Action>,
    settings_id: Option<u64>,
    progress_at: Option<Duration>,
}
impl Demo {
    fn new() -> Self {
        let themes = all_themes()
            .iter()
            .cloned()
            .chain([theme::cyberpunk()])
            .map(Rc::new)
            .collect();
        let mut app = TabApp::new(State {
            pending: vec![],
            themes,
            fake: 0,
            cursor: (1, 1),
            level: 0,
            setting: 0,
            terminal: None,
        });
        settings::defaults(&mut app, Duration::ZERO);
        app.model.title = "tuiframework demo".into();
        app.model.report_focus = true;
        app.startup.push(Command::RequestVersion);
        app.bind("s", "Settings", Msg::Custom(Action::Settings))
            .unwrap();
        app.add_section(pages::showcase()).unwrap();
        app.add_section(pages::catalog()).unwrap();
        app.set_header(|g, m| {
            let status = format!(
                "theme {}  ·  nav {:?}, {:?}  ·  autohide {}",
                m.theme.name(),
                m.nav_position,
                m.nav_mode,
                if m.nav_auto_hide { "on" } else { "off" }
            );
            g.push(
                Row::new()
                    .cell(
                        Cell::new(1, 1)
                            .text(" tuiframework demo")
                            .style(m.theme.text_heading),
                    )
                    .cell(
                        Cell::new(2, 1)
                            .text(status)
                            .align(
                                tuiframework::layout::Alignment::Right,
                                tuiframework::layout::VerticalAlignment::Center,
                            )
                            .style(m.theme.muted_style),
                    ),
            );
        });
        app.on_message(|m, msg| {
            if let Msg::Custom(action) = msg {
                m.custom.pending.push(*action)
            }
            vec![]
        });
        Self {
            app,
            settings_id: None,
            progress_at: None,
        }
    }
    fn actions(&mut self, now: Duration) -> Vec<Command> {
        let mut commands = vec![];
        for action in std::mem::take(&mut self.app.model.custom.pending) {
            let m = &mut self.app.model;
            let mut messages = vec![];
            match action {
                Action::Settings => {
                    if self.settings_id.is_some() {
                        self.close_settings()
                    } else {
                        self.open_settings(now)
                    }
                }
                Action::Close => self.close_settings(),
                Action::Row(d) => {
                    m.custom.setting = (m.custom.setting as i32 + d).rem_euclid(16) as usize;
                    self.open_settings(now)
                }
                Action::Adjust(d) => {
                    settings::adjust(&mut self.app, d, now);
                    self.open_settings(now)
                }
                Action::Reset => {
                    settings::defaults(&mut self.app, now);
                    self.open_settings(now)
                }
                Action::Theme(d) => messages.push(Msg::CycleTheme(m.custom.themes.clone(), d)),
                Action::Fake => m.custom.fake = (m.custom.fake + 1) % 5,
                Action::Cyberpunk => messages.push(Msg::Theme(if m.theme.name() == "Cyberpunk" {
                    m.custom.themes[0].clone()
                } else {
                    m.custom.themes.last().unwrap().clone()
                })),
                Action::Move(x, y) => {
                    m.custom.cursor.0 = (m.custom.cursor.0 + x).clamp(0, 2);
                    m.custom.cursor.1 = (m.custom.cursor.1 + y).clamp(0, 2)
                }
                Action::Notify => {
                    let level = Level::ALL[m.custom.level];
                    let text = [
                        "This is an info notification",
                        "This is a note notification",
                        "This is a tip notification",
                        "This is an important notification",
                        "Operation completed successfully!",
                        "Check your input carefully",
                        "This action may have consequences",
                        "Something went wrong!",
                    ][m.custom.level];
                    m.custom.level = (m.custom.level + 1) % 8;
                    messages.push(Msg::Notify(text.into(), level, 0))
                }
                Action::Modal(i) => {
                    let (name, z, size) =
                        [("Modal A", 5, 70), ("Modal B", 15, 50), ("Modal C", 25, 35)][i];
                    messages.push(toggle(name, z, size))
                }
                Action::Stack => {
                    for (i, size) in [70, 50, 30].into_iter().enumerate() {
                        messages.push(toggle(&format!("Stack {}", i + 1), i as i32 + 1, size))
                    }
                }
                Action::Front => {
                    let open = m.open_modals.contains_key("Modal A");
                    if open {
                        messages.push(Msg::BringToFront("Modal A".into()))
                    }
                    messages.push(Msg::Notify(
                        if open {
                            "Modal A brought to front"
                        } else {
                            "Modal A not open"
                        }
                        .into(),
                        if open { Level::Tip } else { Level::Note },
                        0,
                    ))
                }
                Action::Clear => {
                    messages.push(Msg::ClearOverlays);
                    messages.push(Msg::Notify("All overlays cleared".into(), Level::Info, 0))
                }
                Action::Progress if self.progress_at.is_none() => {
                    messages.push(Msg::Progress(Progress::Normal, 0));
                    self.progress_at = Some(now + Duration::from_millis(120))
                }
                Action::Progress => {}
                Action::Copy => {
                    commands.push(Command::CopyToClipboard(m.theme.name().into()));
                    messages.push(Msg::Notify(
                        format!("Copied {}", m.theme.name()),
                        Level::Success,
                        0,
                    ))
                }
            }
            for msg in messages {
                commands.extend(self.app.update(msg, now))
            }
        }
        commands
    }
    fn close_settings(&mut self) {
        if let Some(id) = self.settings_id.take() {
            self.app.hide_by_id(id)
        }
    }
    fn open_settings(&mut self, now: Duration) {
        self.close_settings();
        let model = &self.app.model;
        let mut o = Overlay::modal();
        o.set_title("Settings")
            .set_exit_key("esc")
            .set_width_pct(85)
            .set_height_pct(85);
        let current = model.custom.setting;
        let values = settings::values(model);
        let theme = model.theme.clone();
        o.set_content_func(move |g| {
            let height = g.area.height;
            let count = usize::from(height.saturating_sub(3)).clamp(1, 16);
            let start = current.saturating_sub(count / 2).min(16 - count);
            for (i, value) in values.iter().enumerate().skip(start).take(count) {
                let style = if i == current {
                    theme.label_style.text
                } else {
                    theme.content_style
                };
                g.push(
                    Row::new()
                        .fixed(1)
                        .cell(Cell::new(1, 1).text(fields::NAMES[i]).style(style))
                        .cell(Cell::new(1, 1).text(value.clone()).style(style)),
                );
            }
            pages::row(g, fields::HELP[current], 2, theme.muted_style);
            pages::row(
                g,
                "↑/↓ row · ←/→ change · r reset · Esc close",
                1,
                theme.footer,
            );
        });
        for (k, a) in [
            ("s", Action::Close),
            ("up", Action::Row(-1)),
            ("down", Action::Row(1)),
            ("left", Action::Adjust(-1)),
            ("right", Action::Adjust(1)),
            ("enter", Action::Adjust(1)),
            ("r", Action::Reset),
        ] {
            o.register_key(k, Msg::Custom(a));
        }
        self.settings_id = Some(self.app.show(o, now).unwrap());
    }
}
fn toggle(name: &str, z: i32, size: i32) -> Msg<Action> {
    Msg::ToggleModal {
        title: name.into(),
        content: format!("z-index {z}, {size}% of the screen.\n\nEsc closes the top overlay."),
        width: size,
        height: size,
        z,
        exit_key: "esc".into(),
    }
}
impl Application for Demo {
    fn request_keyboard_enhancements(&self) -> bool {
        true
    }
    fn settings(&self) -> Settings {
        self.app.settings()
    }
    fn init(&mut self, now: Duration) -> Vec<Command> {
        self.app.init(now)
    }
    fn render(&mut self, r: Rect, b: &mut Buffer) {
        self.app.render(r, b)
    }
    fn report_keyboard(&mut self, v: bool, now: Duration) {
        self.app.report_keyboard(v, now)
    }
    fn report_profile(&mut self, p: ColorProfile, now: Duration) {
        self.app.report_profile(p, now)
    }
    fn report_background(&mut self, v: bool, now: Duration) {
        self.app.report_background(v, now)
    }
    fn report_version(&mut self, name: &str, _: Duration) {
        self.app.model.custom.terminal = Some(name.into())
    }
    fn next_deadline(&self) -> Option<Duration> {
        self.app
            .next_deadline()
            .into_iter()
            .chain(self.progress_at)
            .min()
    }
    fn tick(&mut self, now: Duration) {
        self.app.tick(now);
        if self.progress_at.is_some_and(|at| now >= at) {
            let value = self.app.model.progress_value + 5;
            if value > 100 {
                self.app.update(Msg::Progress(Progress::None, 0), now);
                self.progress_at = None
            } else {
                self.app.update(Msg::Progress(Progress::Normal, value), now);
                self.progress_at = Some(now + Duration::from_millis(120))
            }
        }
    }
    fn on_event(&mut self, e: Event, now: Duration) -> Vec<Command> {
        let mut commands = self.app.on_event(e, now);
        if self
            .settings_id
            .is_some_and(|id| !self.app.has_overlay_id(id))
        {
            self.settings_id = None
        }
        commands.extend(self.actions(now));
        commands
    }
}
fn main() -> io::Result<()> {
    terminal::run(&mut Demo::new())
}
#[cfg(test)]
#[path = "../../conformance/observation.rs"]
mod observation;

#[cfg(test)]
mod tests {
    use super::*;
    use tuiframework::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    fn press(app: &mut Demo, code: KeyCode) -> Vec<Command> {
        app.on_event(
            Event::Key(KeyEvent::new(code, KeyModifiers::NONE)),
            Duration::ZERO,
        )
    }
    fn text(app: &mut Demo) -> String {
        let r = Rect::new(0, 0, 90, 36);
        app.on_event(Event::Resize(r.width, r.height), Duration::ZERO);
        let mut b = Buffer::empty(r);
        app.render(r, &mut b);
        b.content
            .chunks(90)
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }
    #[test]
    fn showcase_and_catalog() {
        let mut demo = Demo::new();
        for (i, title) in ["Welcome", "Themes", "Custom Theme", "Overlays", "Terminal"]
            .iter()
            .enumerate()
        {
            demo.app.navigate(&[0, i, 0, 0]).unwrap();
            assert_eq!(&demo.app.page().unwrap().name, title);
            assert!(text(&mut demo).contains(title));
            press(&mut demo, KeyCode::Char('?'));
            assert_eq!(demo.app.model.overlay_count, 1);
            press(&mut demo, KeyCode::Esc);
            assert_eq!(demo.app.model.overlay_count, 0);
        }
        demo.app.navigate(&[0, 1, 0, 0]).unwrap();
        let before = demo.app.model.theme.name().to_owned();
        press(&mut demo, KeyCode::Right);
        assert_ne!(demo.app.model.theme.name(), before);
        press(&mut demo, KeyCode::Char('a'));
        assert_eq!(demo.app.model.custom.fake, 1);
        demo.app.navigate(&[0, 2, 0, 0]).unwrap();
        press(&mut demo, KeyCode::Char('c'));
        assert_eq!(demo.app.model.theme.name(), "Cyberpunk");
        demo.app.navigate(&[0, 3, 0, 0]).unwrap();
        for (i, k) in ['a', 'b', 'c'].into_iter().enumerate() {
            press(&mut demo, KeyCode::Char(k));
            assert_eq!(demo.app.model.open_modals.len(), i + 1)
        }
        press(&mut demo, KeyCode::Char('f'));
        press(&mut demo, KeyCode::Esc);
        assert!(!demo.app.model.open_modals.contains_key("Modal A"));
        press(&mut demo, KeyCode::Char('x'));
        assert!(demo.app.model.open_modals.is_empty());
        demo.app.update(Msg::ClearOverlays, Duration::ZERO);
        demo.app.navigate(&[0, 4, 0, 0]).unwrap();
        press(&mut demo, KeyCode::Char('p'));
        assert_eq!(demo.app.model.progress, Progress::Normal);
        for i in 1..=21 {
            demo.tick(Duration::from_millis(120 * i))
        }
        assert_eq!(demo.app.model.progress, Progress::None);
        assert!(press(&mut demo, KeyCode::Char('c'))
            .contains(&Command::CopyToClipboard("Cyberpunk".into())));
        demo.app.update(Msg::ClearOverlays, Duration::ZERO);
        for (path, name) in [
            ([1, 0, 0, 2], "Used"),
            ([1, 0, 1, 0], "Laptop"),
            ([1, 0, 2, 0], "Deals"),
            ([1, 1, 1, 0], "Men"),
            ([1, 2, 0, 2], "Office"),
            ([1, 2, 1, 0], "Kitchen"),
            ([1, 2, 2, 0], "Garden"),
        ] {
            demo.app.navigate(&path).unwrap();
            assert!(text(&mut demo).contains(&format!("Products in {name}")));
        }
        press(&mut demo, KeyCode::Right);
        press(&mut demo, KeyCode::Down);
        assert_eq!(demo.app.model.custom.cursor, (2, 2));
    }
    #[test]
    fn settings_dialog() {
        let mut demo = Demo::new();
        press(&mut demo, KeyCode::Char('s'));
        assert!(text(&mut demo).contains("Settings"));
        for i in 0..16 {
            assert_eq!(demo.app.model.custom.setting, i);
            press(&mut demo, KeyCode::Right);
            assert!(text(&mut demo).contains(fields::NAMES[i]));
            press(&mut demo, KeyCode::Down);
        }
        assert!(demo.app.model.follows_background);
        demo.report_background(false, Duration::ZERO);
        assert!(!demo.app.model.theme.is_dark());
        press(&mut demo, KeyCode::Char('r'));
        assert_eq!(demo.app.model.nav_position, NavPosition::Top);
        press(&mut demo, KeyCode::Esc);
        assert_eq!(demo.settings_id, None);
        press(&mut demo, KeyCode::Char('s'));
        press(&mut demo, KeyCode::Char('s'));
        assert!(demo.settings_id.is_none());
    }

    #[test]
    fn go_example_trace() {
        let cases: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../conformance/fixtures/showcase.json")).unwrap();
        let mut demo = Demo::new();
        text(&mut demo);
        for expected in cases {
            let event = expected["event"].as_str().unwrap();
            match event {
                "initial" => {}
                "clear" => {
                    demo.app.update(Msg::ClearOverlays, Duration::ZERO);
                }
                "catalog" => demo.app.navigate(&[1, 0, 0, 2]).unwrap(),
                k => {
                    press(
                        &mut demo,
                        match k {
                            "down" => KeyCode::Down,
                            "right" => KeyCode::Right,
                            "esc" => KeyCode::Esc,
                            "settings" => KeyCode::Char('s'),
                            _ => KeyCode::Char(k.chars().next().unwrap()),
                        },
                    );
                }
            }
            let m = &demo.app.model;
            let names: std::collections::BTreeMap<_, _> =
                m.open_modals.keys().map(|k| (k, true)).collect();
            assert_eq!(
                serde_json::json!({"event":event,"path":demo.app.path(),"title":m.title,"theme":m.theme.name(),"cursor":m.custom.cursor,"fake":m.custom.fake,"position":m.nav_position as u8,"overlays":m.overlay_count,"open_modals":names,"row":m.custom.setting,"progress":m.progress as u8}),
                expected,
                "{event}"
            );
            observation::record(&expected);
        }
    }
}
