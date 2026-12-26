//! Terminal declarations and event dispatch for live and stream-backed applications.
use crate::tabapp::{ColorProfile, Command, MouseMode, Msg, Progress, TabApp};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, buffer::Buffer, layout::Rect, style::Color, Terminal};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub title: String,
    pub focus: bool,
    pub mouse: MouseMode,
    pub colors: Option<(Color, Color)>,
    pub progress: Option<(Progress, u8)>,
}
mod reports;
pub trait Application {
    fn settings(&self) -> Settings;
    fn request_keyboard_enhancements(&self) -> bool {
        false
    }
    fn cursor(&self) -> Option<ratatui::layout::Position> {
        None
    }
    fn render(&mut self, area: Rect, buf: &mut Buffer);
    fn try_render(&mut self, area: Rect, buffer: &mut Buffer) -> io::Result<()> {
        self.render(area, buffer);
        Ok(())
    }
    fn on_event(&mut self, event: Event, now: Duration) -> Vec<Command>;
    fn init(&mut self, _now: Duration) -> Vec<Command> {
        vec![]
    }
    fn tick(&mut self, _now: Duration) {}
    fn next_deadline(&self) -> Option<Duration> {
        None
    }
    fn report_background(&mut self, _dark: bool, _now: Duration) {}
    fn report_version(&mut self, _name: &str, _now: Duration) {}
    fn report_keyboard(&mut self, _enabled: bool, _now: Duration) {}
    fn report_profile(&mut self, _profile: ColorProfile, _now: Duration) {}
}
pub fn key_name(key: KeyEvent) -> String {
    let mut name = String::new();
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        name.push_str("ctrl+")
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        name.push_str("alt+")
    }
    if key.modifiers.contains(KeyModifiers::SHIFT)
        && !matches!(key.code, KeyCode::BackTab)
        && (!matches!(key.code, KeyCode::Char(_)) || key.modifiers != KeyModifiers::SHIFT)
    {
        name.push_str("shift+")
    }
    for (flag, label) in [
        (KeyModifiers::META, "meta+"),
        (KeyModifiers::HYPER, "hyper+"),
        (KeyModifiers::SUPER, "super+"),
    ] {
        if key.modifiers.contains(flag) {
            name.push_str(label)
        }
    }
    let base = match key.code {
        KeyCode::BackTab => "shift+tab",
        KeyCode::Tab => "tab",
        KeyCode::Backspace => "backspace",
        KeyCode::Enter => "enter",
        KeyCode::Left => "left",
        KeyCode::Right => "right",
        KeyCode::Up => "up",
        KeyCode::Down => "down",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        KeyCode::PageUp => "pgup",
        KeyCode::PageDown => "pgdown",
        KeyCode::Delete => "delete",
        KeyCode::Insert => "insert",
        KeyCode::Esc => "esc",
        KeyCode::Char(' ') => "space",
        KeyCode::Char(ch) => {
            if key.modifiers == KeyModifiers::SHIFT {
                name.extend(ch.to_uppercase())
            } else if key.modifiers.contains(KeyModifiers::SHIFT) {
                name.extend(ch.to_lowercase())
            } else {
                name.push(ch)
            };
            return name;
        }
        KeyCode::F(f) => return format!("{name}f{f}"),
        _ => return format!("{name}{:?}", key.code).to_lowercase(),
    };
    name.push_str(base);
    name
}
impl<S, M: Clone> Application for TabApp<S, M> {
    fn request_keyboard_enhancements(&self) -> bool {
        true
    }
    fn report_version(&mut self, name: &str, now: Duration) {
        self.update(Msg::TerminalVersion(name.into()), now);
    }
    fn settings(&self) -> Settings {
        let m = &self.model;
        Settings {
            title: m.title.clone(),
            focus: m.report_focus,
            mouse: m.mouse_mode,
            colors: m
                .terminal_colors
                .then_some((m.theme.palette.fg1, m.theme.palette.bg0)),
            progress: (m.progress != Progress::None).then_some((m.progress, m.progress_value)),
        }
    }
    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        TabApp::render(self, area, buf)
    }
    fn init(&mut self, now: Duration) -> Vec<Command> {
        TabApp::init(self, now)
    }
    fn tick(&mut self, now: Duration) {
        TabApp::tick(self, now)
    }
    fn next_deadline(&self) -> Option<Duration> {
        TabApp::next_deadline(self)
    }
    fn on_event(&mut self, event: Event, now: Duration) -> Vec<Command> {
        self.update(
            match event {
                Event::Key(key) if key.kind != KeyEventKind::Release => Msg::Key(key_name(key)),
                Event::FocusGained => Msg::Focus(true),
                Event::FocusLost => Msg::Focus(false),
                Event::Resize(w, h) => Msg::Resize(w, h),
                other => Msg::Input(other),
            },
            now,
        )
    }
    fn report_keyboard(&mut self, v: bool, now: Duration) {
        self.update(Msg::KeyDisambiguation(v), now);
    }
    fn report_background(&mut self, dark: bool, now: Duration) {
        self.update(Msg::Background(dark), now);
    }
    fn report_profile(&mut self, profile: ColorProfile, now: Duration) {
        self.update(Msg::ColorProfile(profile), now);
    }
}

/// Reports the startup, declaration changes and teardown to a writable terminal stream.
pub struct Session<W: Write> {
    out: W,
    settings: Settings,
    closed: bool,
    keyboard: bool,
}
impl<W: Write> Session<W> {
    pub fn open(out: W) -> io::Result<Self> {
        let mut s = Self {
            out,
            settings: Settings::default(),
            closed: false,
            keyboard: false,
        };
        execute!(
            s.out,
            EnterAlternateScreen,
            cursor::Hide,
            event::EnableBracketedPaste
        )?;
        Ok(s)
    }
    pub fn writer(&mut self) -> &mut W {
        &mut self.out
    }
    fn mouse(&mut self, mode: MouseMode, on: bool) -> io::Result<()> {
        if mode != MouseMode::None {
            let n = if mode == MouseMode::AllMotion {
                1003
            } else {
                1002
            };
            let suffix = if on { 'h' } else { 'l' };
            write!(self.out, "\x1b[?{n}{suffix}\x1b[?1006{suffix}")?
        }
        Ok(())
    }
    pub fn apply(&mut self, s: Settings) -> io::Result<()> {
        let old = std::mem::replace(&mut self.settings, s.clone());
        if s.title != old.title {
            let title: String = s.title.chars().filter(|c| !c.is_control()).collect();
            write!(self.out, "\x1b]2;{title}\x07")?
        }
        if old.focus != s.focus {
            write!(self.out, "\x1b[?1004{}", if s.focus { 'h' } else { 'l' })?
        }
        if old.mouse != s.mouse {
            self.mouse(old.mouse, false)?;
            self.mouse(s.mouse, true)?
        }
        if old.colors != s.colors {
            if let Some((fg, bg)) = s.colors {
                for (slot, col) in [(10, fg), (11, bg)] {
                    if let Color::Rgb(r, g, b) = col {
                        write!(self.out, "\x1b]{slot};#{r:02x}{g:02x}{b:02x}\x07")?
                    }
                }
            } else {
                write!(self.out, "\x1b]110\x07\x1b]111\x07")?
            }
        }
        if old.progress != s.progress {
            let (state, value) = s.progress.unwrap_or((Progress::None, 0));
            let value = value.min(100);
            if state == Progress::None {
                self.out.write_all(b"\x1b]9;4;0\x07")?
            } else {
                write!(self.out, "\x1b]9;4;{};{value}\x07", state as u8)?
            }
        }
        self.out.flush()
    }
    pub fn close(&mut self) -> io::Result<()> {
        if self.closed {
            return Ok(());
        }
        let keyboard = if self.keyboard {
            let result = execute!(self.out, event::PopKeyboardEnhancementFlags);
            self.keyboard = result.is_err();
            result
        } else {
            Ok(())
        };
        let reset = self.apply(Settings::default());
        let leave = execute!(
            self.out,
            event::DisableBracketedPaste,
            cursor::Show,
            LeaveAlternateScreen
        );
        self.closed = leave.is_ok() && reset.is_ok() && keyboard.is_ok();
        keyboard.and(reset).and(leave)
    }
}
impl<W: Write> Drop for Session<W> {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
struct RawMode;
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
fn commands<W: Write>(cmds: &[Command], w: &mut W) -> io::Result<bool> {
    for c in cmds {
        match c {
            Command::Quit => return Ok(true),
            Command::RequestBackground => w.write_all(b"\x1b]11;?\x07")?,
            Command::RequestVersion => w.write_all(b"\x1b[>0q")?,
            Command::CopyToClipboard(text) => reports::clipboard(text, w)?,
            Command::WakeAt(_) => {}
        }
    }
    w.flush()?;
    Ok(false)
}
pub fn run(app: &mut impl Application) -> io::Result<()> {
    terminal::enable_raw_mode()?;
    let _raw = RawMode;
    let mut session = Session::open(io::stdout())?;
    let start = Instant::now();
    let (w, h) = terminal::size()?;
    app.on_event(Event::Resize(w, h), Duration::ZERO);
    let initial = app.init(Duration::ZERO);
    if commands(&initial, session.writer())? {
        return session.close();
    }
    let profile =
        if std::env::var("COLORTERM").is_ok_and(|c| matches!(c.as_str(), "truecolor" | "24bit")) {
            ColorProfile::TrueColor
        } else if std::env::var("TERM").is_ok_and(|c| c.ends_with("256color")) {
            ColorProfile::Ansi256
        } else {
            ColorProfile::Ansi
        };
    app.report_profile(profile, start.elapsed());
    let mut keyboard = false;
    if app.request_keyboard_enhancements()
        && terminal::supports_keyboard_enhancement().unwrap_or(false)
    {
        execute!(
            session.writer(),
            event::PushKeyboardEnhancementFlags(
                event::KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
            )
        )?;
        keyboard = true;
    }
    session.keyboard = keyboard;
    app.report_keyboard(keyboard, start.elapsed());
    let mut reports = reports::Reports::default();
    let mut screen = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    loop {
        let now = start.elapsed();
        app.tick(now);
        session.apply(app.settings())?;
        screen.try_draw(|frame| -> io::Result<()> {
            app.try_render(frame.area(), frame.buffer_mut())?;
            if let Some(pos) = app.cursor() {
                frame.set_cursor_position(pos)
            }
            Ok(())
        })?;
        if commands(&reports.expire(app, start.elapsed()), session.writer())? {
            break;
        }
        let duration = app
            .next_deadline()
            .into_iter()
            .chain(reports.deadline())
            .min()
            .map(|t| t.saturating_sub(start.elapsed()))
            .unwrap_or(Duration::from_secs(3600));
        if event::poll(duration)? {
            let cmds = reports.dispatch(app, event::read()?, start.elapsed());
            if commands(&cmds, session.writer())? {
                break;
            }
        }
    }
    session.close()
}

/// Build a terminal key event for a named chord such as `shift+enter`.
pub fn key_press(name: &str) -> Option<KeyEvent> {
    let name = crate::page::normalize_key(name);
    let (mods, base) = if let Some(prefix) = name.strip_suffix('+') {
        (prefix.trim_end_matches('+'), "+")
    } else {
        name.rsplit_once('+').unwrap_or(("", name))
    };
    let mut flags = KeyModifiers::empty();
    for part in mods.split('+') {
        flags |= match part {
            "ctrl" => KeyModifiers::CONTROL,
            "alt" => KeyModifiers::ALT,
            "shift" => KeyModifiers::SHIFT,
            "super" => KeyModifiers::SUPER,
            "hyper" => KeyModifiers::HYPER,
            "meta" => KeyModifiers::META,
            _ => KeyModifiers::empty(),
        }
    }
    let code = match base {
        "space" => KeyCode::Char(' '),
        "enter" => KeyCode::Enter,
        "esc" => KeyCode::Esc,
        "tab" => KeyCode::Tab,
        "backspace" => KeyCode::Backspace,
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pgup" => KeyCode::PageUp,
        "pgdown" => KeyCode::PageDown,
        "insert" => KeyCode::Insert,
        "delete" => KeyCode::Delete,
        f if f
            .strip_prefix('f')
            .is_some_and(|s| s.parse::<u8>().is_ok_and(|v| (1..=12).contains(&v))) =>
        {
            KeyCode::F(f[1..].parse().ok()?)
        }
        s if s.chars().count() == 1 => {
            let c = s.chars().next()?;
            if flags.is_empty() && c.is_uppercase() {
                flags |= KeyModifiers::SHIFT
            }
            KeyCode::Char(c)
        }
        _ => return None,
    };
    Some(KeyEvent::new(code, flags))
}

/// Construct a key-dispatch message for either a terminal chord or extended text.
pub fn key_message<M>(name: &str) -> Msg<M> {
    Msg::Key(
        key_press(name)
            .map(key_name)
            .unwrap_or_else(|| name.to_owned()),
    )
}

/// Run an application with caller-supplied terminal events, elapsed times and output.
/// The caller supplies the initial screen size and owns its terminal's raw mode.
pub fn run_stream<W: Write>(
    app: &mut impl Application,
    out: W,
    area: Rect,
    events: impl IntoIterator<Item = (Duration, Event)>,
    profile: ColorProfile,
) -> io::Result<()> {
    use ratatui::backend::Backend;
    let mut session = Session::open(out)?;
    let mut area = area;
    let mut previous = Buffer::empty(area);
    let mut events = events.into_iter();
    let mut now = Duration::ZERO;
    app.on_event(Event::Resize(area.width, area.height), now);
    app.report_profile(profile, now);
    if commands(&app.init(now), session.writer())? {
        return session.close();
    }
    let mut reports = reports::Reports::default();
    loop {
        app.tick(now);
        session.apply(app.settings())?;
        let mut frame = Buffer::empty(area);
        app.try_render(area, &mut frame)?;
        let mut backend = CrosstermBackend::new(session.writer());
        let updates = previous.diff(&frame);
        backend.draw(updates.into_iter())?;
        if let Some(pos) = app.cursor() {
            backend.set_cursor_position(pos)?;
            backend.show_cursor()?
        } else {
            backend.hide_cursor()?
        }
        Backend::flush(&mut backend)?;
        previous = frame;
        let Some((at, event)) = events.next() else {
            break;
        };
        now = at;
        if let Event::Resize(w, h) = &event {
            area = Rect::new(0, 0, *w, *h);
            previous = Buffer::empty(area);
        }
        if commands(&reports.expire(app, now), session.writer())?
            || commands(&reports.dispatch(app, event, now), session.writer())?
        {
            break;
        }
    }
    session.close()
}
