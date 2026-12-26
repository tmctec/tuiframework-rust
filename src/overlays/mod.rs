//! Modal and notification content, key capture, and layered rendering.
mod canvas;
use crate::{
    layout::FlexBox,
    page::normalize_key,
    styles::{theme_by_name, Border, FrameStyle, NotificationStyle, Theme},
};
pub use canvas::*;
use ratatui::{
    buffer::Buffer,
    style::{Color, Modifier, Style},
    widgets::Padding,
};
use std::{
    cell::{Ref, RefCell},
    collections::BTreeMap,
    fmt,
    rc::Rc,
    time::Duration,
};
mod render;
pub(crate) use render::border_gradient;
mod stack;
pub use stack::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Position {
    TopLeft,
    TopCenter,
    TopRight,
    CenterLeft,
    #[default]
    Center,
    CenterRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}
impl Position {
    pub fn code(self) -> &'static str {
        match self {
            Self::TopLeft => "LT",
            Self::TopCenter => "CT",
            Self::TopRight => "RT",
            Self::CenterLeft => "LC",
            Self::Center => "CC",
            Self::CenterRight => "RC",
            Self::BottomLeft => "LB",
            Self::BottomCenter => "CB",
            Self::BottomRight => "RB",
        }
    }
}
pub fn calculate_position(
    pos: &str,
    width: u16,
    height: u16,
    screen_width: u16,
    screen_height: u16,
) -> (u16, u16) {
    let [horizontal, vertical] = *<&[u8; 2]>::try_from(pos.as_bytes()).unwrap_or(b"CC");
    let x = screen_width.saturating_sub(width);
    let y = screen_height.saturating_sub(height);
    (
        match horizontal {
            b'R' => x,
            b'C' => x / 2,
            _ => 0,
        },
        match vertical {
            b'B' => y,
            b'C' => y / 2,
            _ => 0,
        },
    )
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(usize)]
pub enum Level {
    #[default]
    Info,
    Note,
    Tip,
    Important,
    Success,
    Warning,
    Caution,
    Error,
}
impl Level {
    /// Convert a severity index, falling back to Info for unknown values.
    pub fn from_index(index: isize) -> Self {
        Self::ALL.get(index as usize).copied().unwrap_or_default()
    }
    pub const ALL: [Self; 8] = [
        Self::Info,
        Self::Note,
        Self::Tip,
        Self::Important,
        Self::Success,
        Self::Warning,
        Self::Caution,
        Self::Error,
    ];
}
impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}
#[derive(Clone, Debug)]
pub struct NotificationSettings {
    pub position: Position,
    pub width: u16,
    pub height: u16,
    pub width_pct: u16,
    pub height_pct: u16,
    pub padding: Padding,
    pub border: Border,
    pub blocking: bool,
    pub timeout: Duration,
    pub exit_key: String,
    pub levels: [NotificationStyle; 8],
}
impl Default for NotificationSettings {
    fn default() -> Self {
        Self::from_theme(theme_by_name("Dracula").unwrap())
    }
}
impl NotificationSettings {
    pub fn set_exit_key(&mut self, key: &str) -> &mut Self {
        self.exit_key = normalize_key(key).into();
        self
    }
    pub fn from_theme(theme: &Theme) -> Self {
        Self {
            position: Position::TopRight,
            width: 50,
            height: 3,
            width_pct: 0,
            height_pct: 0,
            padding: Padding::horizontal(1),
            border: theme.notif_border,
            blocking: false,
            timeout: Duration::from_secs(3),
            exit_key: "esc".into(),
            levels: Self::levels_from(theme),
        }
    }
    fn levels_from(theme: &Theme) -> [NotificationStyle; 8] {
        [
            &theme.notif_info,
            &theme.notif_note,
            &theme.notif_tip,
            &theme.notif_important,
            &theme.notif_success,
            &theme.notif_warning,
            &theme.notif_caution,
            &theme.notif_error,
        ]
        .map(Clone::clone)
    }
    pub fn apply_theme(&mut self, theme: &Theme) -> &mut Self {
        self.levels = Self::levels_from(theme);
        self.border = theme.notif_border;
        self
    }
    pub fn level_style(&self, index: isize) -> &NotificationStyle {
        self.levels.get(index as usize).unwrap_or(&self.levels[0])
    }
    pub fn set_level_style(&mut self, index: isize, style: NotificationStyle) -> &mut Self {
        if let Some(slot) = self.levels.get_mut(index as usize) {
            *slot = style;
        }
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayError {
    NoExitKey,
    KeyConflict { key: String, exit: bool },
}
impl fmt::Display for OverlayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoExitKey => {
                f.write_str("overlay must have an exit key defined: call SetExitKey()")
            }
            Self::KeyConflict { key, exit } => write!(
                f,
                "overlay key conflicts with hardcoded binding: {}key {key:?}",
                if *exit { "exit " } else { "" }
            ),
        }
    }
}
impl std::error::Error for OverlayError {}
type Builder = Rc<dyn Fn(&mut FlexBox)>;
#[derive(Clone)]
pub struct Overlay<M = ()> {
    content: String,
    flexbox: RefCell<Option<FlexBox>>,
    builder: Option<Builder>,
    size: u16,
    width_pct: u16,
    height_pct: u16,
    width_fixed: u16,
    height_fixed: u16,
    pub position: Position,
    pub blocking: bool,
    pub keys: BTreeMap<String, M>,
    pub exit_key: String,
    frame: FrameStyle,
    title: String,
    title_style: Style,
    pub visible: bool,
    pub z_index: i32,
    pub timeout: Duration,
    notification: Option<(Level, String, NotificationSettings)>,
    shared_settings: bool,
    follows_theme: bool,
    border_override: Option<Color>,
    cache: RefCell<Option<((u16, u16), Buffer)>>,
}
impl<M> Default for Overlay<M> {
    fn default() -> Self {
        Self {
            content: String::new(),
            flexbox: RefCell::new(None),
            builder: None,
            size: 80,
            width_pct: 0,
            height_pct: 0,
            width_fixed: 0,
            height_fixed: 0,
            position: Position::Center,
            blocking: true,
            keys: BTreeMap::new(),
            exit_key: String::new(),
            frame: FrameStyle {
                border: Border::Rounded,
                padding: Padding::new(2, 2, 1, 1),
                ..Default::default()
            },
            title: String::new(),
            title_style: Style::new().add_modifier(Modifier::BOLD),
            visible: false,
            z_index: 0,
            timeout: Duration::ZERO,
            notification: None,
            shared_settings: false,
            follows_theme: false,
            border_override: None,
            cache: Default::default(),
        }
    }
}
impl<M> Overlay<M> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn modal() -> Self {
        let mut m = Self::new();
        m.apply_theme(theme_by_name("Dracula").unwrap());
        m
    }
    pub fn notification(
        message: impl Into<String>,
        level: Level,
        config: &NotificationSettings,
    ) -> Self {
        let mut n = Self::new();
        n.position = config.position;
        n.blocking = config.blocking;
        n.set_exit_key(&config.exit_key);
        n.timeout = config.timeout;
        if config.width > 0 {
            n.set_width(config.width.into());
        } else if config.width_pct > 0 {
            n.set_width_pct(config.width_pct.into());
        }
        if config.height > 0 {
            n.set_height(config.height.into());
        } else if config.height_pct > 0 {
            n.set_height_pct(config.height_pct.into());
        }
        n.notification = Some((level, message.into(), config.clone()));
        n.restyle_notification();
        n
    }
    fn restyle_notification(&mut self) {
        let Some((level, msg, config)) = &self.notification else {
            return;
        };
        let defaults = self.shared_settings.then(|| {
            notification_config()
                .read()
                .unwrap_or_else(|p| p.into_inner())
        });
        let config = defaults.as_deref().unwrap_or(config);
        let paint = &config.levels[*level as usize];
        self.content = if paint.icon.is_empty() {
            msg.clone()
        } else {
            format!("{} {msg}", paint.icon)
        };
        self.frame = FrameStyle {
            text: Style::new().fg(paint.foreground).bg(paint.background),
            border: config.border,
            border_style: Style::new().fg(paint.border).bg(paint.background),
            padding: config.padding,
            ..Default::default()
        };
        self.invalidate();
    }
    pub fn level(&self) -> Option<Level> {
        self.notification.as_ref().map(|(l, _, _)| *l)
    }
    pub fn message(&self) -> Option<&str> {
        self.notification.as_ref().map(|(_, m, _)| m.as_str())
    }
    pub fn set_level(&mut self, level: Level) -> &mut Self {
        if let Some((l, _, _)) = self.notification.as_mut() {
            *l = level;
        }
        self.restyle_notification();
        self
    }
    pub fn apply_theme(&mut self, t: &Theme) -> &mut Self {
        self.frame = FrameStyle {
            text: Style::new().fg(t.palette.fg1).bg(t.modal_background),
            border: t.modal_border,
            border_style: Style::new()
                .fg(self.border_override.unwrap_or(t.modal_border_color))
                .bg(t.modal_background),
            border_blend: if self.border_override.is_some() {
                Vec::new()
            } else {
                t.border_blend.clone()
            },
            padding: Padding::new(2, 2, 1, 1),
            ..Default::default()
        };
        self.title_style = t.modal_title;
        self.follows_theme = true;
        self.invalidate()
    }
    pub fn follows_theme(&self) -> bool {
        self.follows_theme
    }
    pub fn size(&self) -> u16 {
        self.size
    }
    pub fn width_pct(&self) -> u16 {
        self.width_pct
    }
    pub fn height_pct(&self) -> u16 {
        self.height_pct
    }
    pub fn width_fixed(&self) -> u16 {
        self.width_fixed
    }
    pub fn height_fixed(&self) -> u16 {
        self.height_fixed
    }
    pub fn content(&self) -> &str {
        &self.content
    }
    pub fn flexbox(&self) -> Ref<'_, Option<FlexBox>> {
        self.flexbox.borrow()
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn style(&self) -> &FrameStyle {
        &self.frame
    }
    pub fn effective_width(&self) -> u16 {
        if self.width_pct > 0 {
            self.width_pct
        } else {
            self.size
        }
    }
    pub fn effective_height(&self) -> u16 {
        if self.height_pct > 0 {
            self.height_pct
        } else {
            self.size
        }
    }
    pub fn calculate_dimensions(&self, w: u16, h: u16) -> (u16, u16) {
        let calc = |container: u16, fixed: u16, pct: u16| {
            if fixed > 0 {
                fixed.min(container)
            } else {
                (u32::from(container) * u32::from(pct) / 100) as u16
            }
        };
        (
            calc(w, self.width_fixed, self.effective_width()),
            calc(h, self.height_fixed, self.effective_height()),
        )
    }
    fn invalidate(&mut self) -> &mut Self {
        self.cache.get_mut().take();
        self
    }
    pub fn set_size(&mut self, p: i32) -> &mut Self {
        self.size = p.clamp(1, 100) as u16;
        self.width_pct = 0;
        self.height_pct = 0;
        self.invalidate()
    }
    pub fn set_width_pct(&mut self, p: i32) -> &mut Self {
        self.width_pct = p.clamp(1, 100) as u16;
        self.width_fixed = 0;
        self.invalidate()
    }
    pub fn set_height_pct(&mut self, p: i32) -> &mut Self {
        self.height_pct = p.clamp(1, 100) as u16;
        self.height_fixed = 0;
        self.invalidate()
    }
    pub fn set_width(&mut self, w: i32) -> &mut Self {
        self.width_fixed = w.clamp(1, u16::MAX.into()) as u16;
        self.width_pct = 0;
        self.invalidate()
    }
    pub fn set_height(&mut self, h: i32) -> &mut Self {
        self.height_fixed = h.clamp(1, u16::MAX.into()) as u16;
        self.height_pct = 0;
        self.invalidate()
    }
    pub fn set_flexbox(&mut self, f: FlexBox) -> &mut Self {
        *self.flexbox.get_mut() = Some(f);
        self.invalidate()
    }
    pub fn set_content_func(&mut self, build: impl Fn(&mut FlexBox) + 'static) -> &mut Self {
        let mut grid = FlexBox::new();
        build(&mut grid);
        self.builder = Some(Rc::new(build));
        self.set_flexbox(grid)
    }
    pub fn set_content(&mut self, text: impl Into<String>) -> &mut Self {
        if let Some((_, m, _)) = self.notification.as_mut() {
            *m = text.into();
            self.restyle_notification();
        } else {
            self.content = text.into();
        }
        self.invalidate()
    }
    pub fn set_title(&mut self, title: impl Into<String>) -> &mut Self {
        self.title = title.into();
        self.invalidate()
    }
    pub fn set_title_style(&mut self, s: Style) -> &mut Self {
        self.title_style = s;
        self.invalidate()
    }
    pub fn set_style(&mut self, s: FrameStyle) -> &mut Self {
        self.frame = s;
        self.follows_theme = false;
        self.invalidate()
    }
    pub fn set_border(&mut self, b: Border) -> &mut Self {
        self.frame.border = b;
        self.invalidate()
    }
    pub fn set_border_foreground(&mut self, c: Color) -> &mut Self {
        self.frame.border_blend.clear();
        self.frame.border_style = self.frame.border_style.fg(c);
        self.invalidate()
    }
    pub fn set_border_color(&mut self, c: Color) -> &mut Self {
        self.border_override = Some(c);
        self.set_border_foreground(c)
    }
    pub fn set_border_blend(&mut self, colors: &[Color]) -> &mut Self {
        self.frame.border_blend.clear();
        if colors.len() >= 2 {
            self.frame.border_blend.extend_from_slice(colors);
        }
        self.invalidate()
    }
    pub fn set_border_background(&mut self, c: Color) -> &mut Self {
        self.frame.border_style = self.frame.border_style.bg(c);
        self.invalidate()
    }
    pub fn set_background(&mut self, c: Color) -> &mut Self {
        self.frame.text = self.frame.text.bg(c);
        self.invalidate()
    }
    pub fn set_foreground(&mut self, c: Color) -> &mut Self {
        self.frame.text = self.frame.text.fg(c);
        self.invalidate()
    }
    pub fn set_padding(&mut self, v: u16, h: u16) -> &mut Self {
        self.frame.padding = Padding::new(h, h, v, v);
        self.invalidate()
    }
    pub fn set_timeout(&mut self, d: Duration) -> &mut Self {
        self.timeout = d;
        self
    }
    pub fn set_position(&mut self, p: Position) -> &mut Self {
        self.position = p;
        self
    }
    pub fn set_blocking(&mut self, b: bool) -> &mut Self {
        self.blocking = b;
        self
    }
    pub fn set_exit_key(&mut self, k: &str) -> &mut Self {
        self.exit_key = normalize_key(k).into();
        self
    }
    pub fn register_key(&mut self, k: &str, msg: M) -> &mut Self {
        self.keys.insert(normalize_key(k).into(), msg);
        self
    }
    pub fn register_keys(&mut self, bindings: impl IntoIterator<Item = (String, M)>) -> &mut Self {
        for (k, m) in bindings {
            self.register_key(&k, m);
        }
        self
    }
    pub fn has_key(&self, k: &str) -> bool {
        self.keys.contains_key(k)
    }
    pub fn set_z_index(&mut self, z: i32) -> &mut Self {
        self.z_index = z;
        self
    }
    pub fn show(&mut self) -> &mut Self {
        self.visible = true;
        self
    }
    pub fn hide(&mut self) -> &mut Self {
        self.visible = false;
        self
    }
    pub fn validate(&self) -> Result<(), OverlayError> {
        if self.exit_key.is_empty() {
            Err(OverlayError::NoExitKey)
        } else {
            Ok(())
        }
    }
}

/// Shared defaults for notifications constructed with the level shortcuts.
pub fn notification_config() -> &'static std::sync::RwLock<NotificationSettings> {
    static CONFIG: std::sync::LazyLock<std::sync::RwLock<NotificationSettings>> =
        std::sync::LazyLock::new(|| std::sync::RwLock::new(NotificationSettings::default()));
    &CONFIG
}

pub fn notification<M>(message: impl Into<String>, level: Level) -> Overlay<M> {
    let settings = notification_config()
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut overlay = Overlay::notification(message, level, &settings);
    overlay.shared_settings = true;
    overlay
}
pub fn info<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Info)
}
pub fn note<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Note)
}
pub fn tip<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Tip)
}
pub fn important<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Important)
}
pub fn success<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Success)
}
pub fn warning<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Warning)
}
pub fn caution<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Caution)
}
pub fn error<M>(message: impl Into<String>) -> Overlay<M> {
    notification(message, Level::Error)
}
