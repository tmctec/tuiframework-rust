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
    Modal(char),
    Stack,
    Front(char),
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
type SettingsView = Rc<std::cell::RefCell<Option<(usize, Vec<String>, Theme)>>>;
struct Demo {
    app: TabApp<State, Action>,
    settings_id: Option<u64>,
    settings_view: SettingsView,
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
        app.model.nav_height = 2;
        app.side_width = 22;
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
                    .cell(Cell::new(1, 1).text(" tuiframework demo").style(
                        if m.header_frame == Frame::Fill {
                            m.theme
                                .header_fill
                                .add_modifier(tuiframework::ratatui::style::Modifier::BOLD)
                        } else {
                            m.theme.text_heading
                        },
                    ))
                    .cell(
                        Cell::new(2, 1)
                            .text(status)
                            .align(
                                tuiframework::layout::Alignment::Right,
                                tuiframework::layout::VerticalAlignment::Center,
                            )
                            .style(if m.header_frame == Frame::Fill {
                                m.theme.header_fill
                            } else {
                                m.theme.muted_style
                            }),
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
            settings_view: Default::default(),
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
                    m.custom.cursor.0 = m.custom.cursor.0.saturating_add(x).clamp(0, 2);
                    m.custom.cursor.1 = m.custom.cursor.1.saturating_add(y).clamp(0, 2)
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
                Action::Modal(id) => {
                    let p = &m.theme.palette;
                    let (z,size,detail,border)=match id {
                        'A'=>(5,70,"Press a again to close it, f to bring it to the front,\nor Esc to close whichever overlay is on top.",p.primary),
                        'B'=>(15,50,"It renders above Modal A.",p.secondary),
                        'C'=>(25,35,"It renders above A and B.",p.success),
                        _=>continue
                    };
                    messages.push(toggle(
                        &format!("Modal {id}"),
                        format!("z-index {z}, {size}% of the screen.\n\n{detail}"),
                        z,
                        size,
                        border,
                    ));
                }
                Action::Stack => {
                    let p = &m.theme.palette;
                    for (i, (size, border)) in [(70, p.fg3), (50, p.warning), (30, p.error)]
                        .into_iter()
                        .enumerate()
                    {
                        let z = i as i32 + 1;
                        let detail = if z == 1 {
                            " Esc closes the top one first."
                        } else {
                            ""
                        };
                        messages.push(toggle(
                            &format!("Stack {z}"),
                            format!("z-index {z}, {size}%.{detail}"),
                            z,
                            size,
                            border,
                        ));
                    }
                }
                Action::Front(id) => {
                    if !matches!(id, 'A'..='C') {
                        continue;
                    }
                    let title = format!("Modal {id}");
                    let open = m.open_modals.contains_key(&title);
                    if open {
                        messages.push(Msg::BringToFront(title.clone()));
                    }
                    let (suffix, level) = if open {
                        (" brought to front", Level::Tip)
                    } else {
                        (" not open", Level::Note)
                    };
                    messages.push(Msg::Notify(format!("{title}{suffix}"), level, 0));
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
            self.app.hide_by_id(id);
        }
    }
    fn open_settings(&mut self, now: Duration) {
        let model = &self.app.model;
        self.settings_view.replace(Some((
            model.custom.setting,
            settings::values(model).into(),
            model.theme.clone(),
        )));
        if self
            .settings_id
            .is_some_and(|id| self.app.has_overlay_id(id))
        {
            return;
        }
        let view = self.settings_view.clone();
        let mut o = Overlay::modal();
        o.set_title("Settings")
            .set_exit_key("esc")
            .set_z_index(50)
            .set_width(66)
            .set_height(26);
        o.set_content_func(move |g| {
            let snapshot = view.borrow();
            let (current, values, theme) = snapshot.as_ref().expect("open settings view");
            let current = *current;
            let height = g.area.height;
            let (start, count) = settings::row_window(current, height.saturating_sub(3));
            for (i, value) in values.iter().enumerate().skip(start).take(count) {
                let style = if i == current {
                    theme.label_style.text
                } else {
                    theme.content_style
                };
                g.push(
                    Row::new()
                        .fixed(1)
                        .cell(
                            Cell::new(1, 1)
                                .fixed_width(22)
                                .text(format!("  {}", fields::NAMES[i]))
                                .style(style),
                        )
                        .cell(
                            Cell::new(1, 1)
                                .text(if i == current {
                                    format!("◂ {value} ▸")
                                } else {
                                    format!("  {value}")
                                })
                                .style(style),
                        ),
                );
            }
            pages::row(g, fields::HELP[current], 2, theme.muted_style);
            pages::row(
                g,
                format!(
                    "↑/↓ row {}/16 · ←/→ or Enter change · r reset · Esc close",
                    current + 1
                ),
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
            ("space", Action::Adjust(1)),
            ("r", Action::Reset),
        ] {
            o.register_key(k, Msg::Custom(a));
        }
        o.register_key("q", Msg::Quit);
        self.settings_id = Some(self.app.show(o, now).unwrap());
    }
}
fn toggle(
    name: &str,
    content: String,
    z: i32,
    size: i32,
    border: tuiframework::ratatui::style::Color,
) -> Msg<Action> {
    Msg::ToggleModal {
        title: name.into(),
        content,
        width: size,
        height: size,
        z,
        exit_key: "esc".into(),
        border_color: Some(border),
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
#[cfg(test)]
#[path = "reference_tests.rs"]
mod reference_tests;
