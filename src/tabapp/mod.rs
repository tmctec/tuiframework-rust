//! Stateful page trees, key dispatch, terminal reports and timed navigation.
use crate::layout::FlexBox;
use crate::overlays::{Overlay, OverlayError, OverlayStack};
use crate::page::{normalize_key, KeyBinding, Page};
use crate::styles::{theme_by_name, Theme};
use ratatui::layout::Rect;
use std::{collections::BTreeMap, rc::Rc, time::Duration};

mod navigation;
mod update;
mod view;
pub use navigation::{Breadcrumb, Section};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavMode {
    #[default]
    Compact,
    Expanded,
    Path,
    Columns,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NavPosition {
    #[default]
    Top,
    Left,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Frame {
    #[default]
    None,
    Theme,
    Single,
    Double,
    Fill,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MouseMode {
    #[default]
    None,
    CellMotion,
    AllMotion,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Progress {
    #[default]
    None,
    Normal,
    Error,
    Indeterminate,
    Warning,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorProfile {
    #[default]
    Unknown,
    NoTty,
    Ascii,
    Ansi,
    Ansi256,
    TrueColor,
}

pub struct Model<S = ()> {
    pub custom: S,
    pub content_background: Option<ratatui::style::Color>,
    pub nav_mode: NavMode,
    pub nav_position: NavPosition,
    pub nav_auto_hide: bool,
    pub nav_timeout: Duration,
    pub tab_timeout: Duration,
    pub navigating: bool,
    pub active_page: usize,
    pub theme: Theme,
    pub nav_below_header: bool,
    pub header_height: u16,
    pub nav_height: u16,
    pub footer_height: u16,
    pub header_frame: Frame,
    pub footer_frame: Frame,
    pub nav_border: bool,
    pub content_border: bool,
    pub key_glow: bool,
    pub title: String,
    pub terminal_colors: bool,
    pub report_focus: bool,
    pub mouse_mode: MouseMode,
    pub progress: Progress,
    pub progress_value: u8,
    pub focused: bool,
    pub dark_background: bool,
    pub background_known: bool,
    pub follows_background: bool,
    pub color_profile: ColorProfile,
    pub key_disambiguation: bool,
    pub overlay_count: usize,
    pub open_modals: BTreeMap<String, u64>,
}
impl<S> Model<S> {
    pub fn new(custom: S) -> Self {
        Self {
            custom,
            content_background: None,
            nav_mode: NavMode::Compact,
            nav_position: NavPosition::Top,
            nav_auto_hide: true,
            nav_timeout: Duration::from_secs(2),
            tab_timeout: Duration::from_secs(2),
            navigating: false,
            active_page: 0,
            theme: theme_by_name("Dracula").unwrap().clone(),
            nav_below_header: true,
            header_height: 1,
            nav_height: 3,
            footer_height: 3,
            header_frame: Frame::None,
            footer_frame: Frame::None,
            nav_border: false,
            content_border: false,
            key_glow: true,
            title: String::new(),
            terminal_colors: false,
            report_focus: false,
            mouse_mode: MouseMode::None,
            progress: Progress::None,
            progress_value: 0,
            focused: true,
            dark_background: true,
            background_known: false,
            follows_background: false,
            color_profile: ColorProfile::Unknown,
            key_disambiguation: false,
            overlay_count: 0,
            open_modals: BTreeMap::new(),
        }
    }
}
/// Keyed application state for callers that store values of different types.
pub type CustomValues = BTreeMap<String, Box<dyn std::any::Any>>;
impl Model<CustomValues> {
    pub fn set_custom<T: 'static>(&mut self, key: impl Into<String>, value: T) -> &mut Self {
        self.custom.insert(key.into(), Box::new(value));
        self
    }
    pub fn get_custom<T: 'static>(&self, key: &str) -> Option<&T> {
        self.custom.get(key)?.downcast_ref::<T>()
    }
}
impl Frame {
    pub fn bordered(self) -> bool {
        matches!(self, Self::Theme | Self::Single | Self::Double)
    }
}
impl std::fmt::Display for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::fmt::Display for NavMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
#[derive(Clone, Debug)]
pub enum Msg<M = ()> {
    NoOp,
    Quit,
    Key(String),
    Resize(u16, u16),
    Tick,
    Focus(bool),
    Background(bool),
    ColorProfile(ColorProfile),
    KeyDisambiguation(bool),
    TerminalVersion(String),
    Input(crossterm::event::Event),
    Custom(M),
    SetMode(NavMode),
    CycleMode,
    TogglePosition {
        left_width: u16,
    },
    SetSideWidth(u16),
    ToggleAutoHide,
    SetNavTimeout(Duration),
    SetTabTimeout(Duration),
    AdjustNavTimeout(i64),
    AdjustTabTimeout(i64),
    SetHeaderHeight(u16),
    SetFooterHeight(u16),
    SetHeaderFrame(Frame),
    SetFooterFrame(Frame),
    ToggleHeaderBorder,
    ToggleFooterBorder,
    ToggleContentBorder,
    ToggleNavBorder,
    ToggleNavBelowHeader,
    ToggleKeyGlow,
    NextSection,
    PrevSection,
    Page(usize),
    NextPage,
    PrevPage,
    Path(Vec<usize>),
    EnterSection(usize, usize),
    PopBreadcrumb(usize),
    Theme(Rc<Theme>),
    CycleTheme(Vec<Rc<Theme>>, i32),
    AdaptiveTheme(Rc<Theme>, Rc<Theme>),
    DismissOverlay,
    ClearOverlays,
    BringToFront(String),
    Notify(String, crate::overlays::Level, i32),
    ShowModal {
        title: String,
        content: String,
        size: i32,
        z: i32,
    },
    ToggleModal {
        title: String,
        content: String,
        width: i32,
        height: i32,
        z: i32,
        exit_key: String,
        border_color: Option<ratatui::style::Color>,
    },
    Title(String),
    ToggleTerminalColors,
    ToggleReportFocus,
    MouseMode(MouseMode),
    Progress(Progress, u8),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Command {
    Quit,
    RequestBackground,
    RequestVersion,
    CopyToClipboard(String),
    WakeAt(Duration),
}
pub type AppPage<S, M> = Page<Model<S>, Msg<M>>;
type Handler<S, M> = Box<dyn FnMut(&mut Model<S>, &Msg<M>) -> (bool, Vec<Command>)>;
type Header<S> = Rc<dyn Fn(&mut FlexBox, &Model<S>)>;
pub struct TabApp<S = (), M = ()> {
    pub model: Model<S>,
    pub header: Option<Header<S>>,
    pub viewport: Rect,
    root: Option<Section<S, M>>,
    path: Vec<usize>,
    crumbs: Vec<Breadcrumb>,
    pub nav_level: usize,
    pub focused_crumb: Option<usize>,
    pub nav_hidden: bool,
    pub side_width: u16,
    pub bindings: BTreeMap<String, KeyBinding<Msg<M>>>,
    pub footer_separator: String,
    pub forward_key: String,
    pub reverse_key: String,
    pub glow_key: Option<String>,
    pub glow_duration: Duration,
    handler: Option<Handler<S, M>>,
    overlays: OverlayStack<Msg<M>>,
    adaptive: Option<(Rc<Theme>, Rc<Theme>)>,
    nav_deadline: Option<Duration>,
    tab_deadline: Option<Duration>,
    glow_deadline: Option<Duration>,
    pub startup: Vec<Command>,
}
impl<S: Default, M: Clone> Default for TabApp<S, M> {
    fn default() -> Self {
        Self::new(S::default())
    }
}
impl<S, M: Clone> TabApp<S, M> {
    pub fn new(custom: S) -> Self {
        let mut app = Self {
            model: Model::new(custom),
            header: None,
            viewport: Rect::default(),
            root: None,
            path: vec![0],
            crumbs: vec![],
            nav_level: 0,
            focused_crumb: None,
            nav_hidden: false,
            side_width: 20,
            bindings: BTreeMap::new(),
            footer_separator: " • ".into(),
            forward_key: "tab".into(),
            reverse_key: "shift+tab".into(),
            glow_key: None,
            glow_duration: Duration::from_millis(300),
            handler: None,
            overlays: OverlayStack::new(),
            adaptive: None,
            nav_deadline: None,
            tab_deadline: None,
            glow_deadline: None,
            startup: Vec::new(),
        };
        for (key, label, msg) in [
            ("q", "Quit", Msg::Quit),
            ("tab", "", Msg::NoOp),
            ("shift+tab", "", Msg::NoOp),
        ] {
            app.bind(key, label, msg).unwrap();
        }
        app.apply_theme(theme_by_name("Dracula").unwrap());
        app
    }
    pub fn bind(&mut self, key: &str, label: &str, message: Msg<M>) -> Result<(), String> {
        let key = normalize_key(key);
        if Self::reserved(key) {
            return Err(format!("key {key:?} is hardcoded and cannot be overridden"));
        }
        self.bindings.insert(
            key.into(),
            KeyBinding {
                key: key.into(),
                label: label.into(),
                message,
            },
        );
        Ok(())
    }
    pub fn unbind(&mut self, key: &str) -> &mut Self {
        self.bindings.remove(normalize_key(key));
        self
    }
    pub fn reserved(key: &str) -> bool {
        matches!(key, "ctrl+c" | "ctrl+q")
    }
    pub fn set_border_blend(&mut self, colors: &[ratatui::style::Color]) {
        self.model.theme.border_blend = if colors.len() > 1 {
            colors.to_vec()
        } else {
            vec![]
        };
    }
    pub fn on_message(
        &mut self,
        mut f: impl FnMut(&mut Model<S>, &Msg<M>) -> Vec<Command> + 'static,
    ) {
        self.on_message_result(move |model, msg| (true, f(model, msg)));
    }
    pub fn on_message_result(
        &mut self,
        f: impl FnMut(&mut Model<S>, &Msg<M>) -> (bool, Vec<Command>) + 'static,
    ) {
        self.handler = Some(Box::new(f));
    }
    pub fn set_header(&mut self, f: impl Fn(&mut FlexBox, &Model<S>) + 'static) {
        self.header = Some(Rc::new(f));
    }
    pub fn show(
        &mut self,
        mut overlay: Overlay<Msg<M>>,
        now: Duration,
    ) -> Result<u64, OverlayError> {
        if overlay.follows_theme() {
            overlay.apply_theme(&self.model.theme);
        }
        let id = self.overlays.show(overlay, now)?;
        self.sync_overlays();
        Ok(id)
    }
    pub fn overlays(&self) -> &OverlayStack<Msg<M>> {
        &self.overlays
    }
    pub fn set_navigation_keys(&mut self, forward: &str, reverse: &str) {
        self.forward_key = normalize_key(forward).into();
        self.reverse_key = normalize_key(reverse).into();
    }
    pub fn bring_to_front(&mut self, id: u64) {
        self.overlays.bring_to_front(id)
    }
    pub fn has_overlay_id(&self, id: u64) -> bool {
        self.overlays.get(id).is_some()
    }
    pub fn hide_by_id(&mut self, id: u64) -> bool {
        let hidden = self.overlays.hide_by_id(id);
        self.sync_overlays();
        hidden
    }
    fn sync_overlays(&mut self) {
        self.model.overlay_count = self.overlays.len();
        self.model
            .open_modals
            .retain(|_, id| self.overlays.get(*id).is_some());
    }
    fn apply_theme(&mut self, theme: &Theme) {
        self.model.theme = theme.clone();
        self.model.content_background = Some(theme.palette.bg0);
        self.overlays.apply_theme(theme);
        crate::overlays::notification_config()
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .apply_theme(theme);
    }
}
