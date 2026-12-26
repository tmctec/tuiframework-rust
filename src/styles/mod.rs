//! Theme registry, semantic color cascade, and component styles.
use ratatui::{
    style::{Color, Modifier, Style},
    symbols::border,
    widgets::{Borders, Padding},
};
use std::sync::LazyLock;
mod derive;
mod palette;
pub use derive::{blend, contrast, hex, is_dark, must_palette_from, palette_from, LowContrast};
pub use palette::{all_palettes, palette_by_name, Palette};

pub const fn rgb24(value: u32) -> Color {
    Color::Rgb((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Border {
    #[default]
    None,
    Plain,
    Rounded,
    Double,
    Hidden,
    Thick,
    Custom(border::Set),
}
impl Border {
    pub fn symbols(self) -> border::Set {
        match self {
            Self::Plain => border::PLAIN,
            Self::Rounded => border::ROUNDED,
            Self::Double => border::DOUBLE,
            Self::Thick => border::THICK,
            Self::Custom(s) => s,
            Self::Hidden | Self::None => border::Set {
                top_left: " ",
                top_right: " ",
                bottom_left: " ",
                bottom_right: " ",
                vertical_left: " ",
                vertical_right: " ",
                horizontal_top: " ",
                horizontal_bottom: " ",
            },
        }
    }
}

/// A component style includes its frame and spacing in terminal cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameStyle {
    pub text: Style,
    pub border: Border,
    pub sides: Borders,
    pub border_style: Style,
    pub padding: Padding,
    pub margin: Padding,
    pub border_blend: Vec<Color>,
}
impl Default for FrameStyle {
    fn default() -> Self {
        Self {
            text: Style::new(),
            border: Border::None,
            sides: Borders::ALL,
            border_style: Style::new(),
            padding: Padding::ZERO,
            margin: Padding::ZERO,
            border_blend: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationStyle {
    pub foreground: Color,
    pub background: Color,
    pub border: Color,
    pub icon: String,
}
impl NotificationStyle {
    fn new(foreground: Color, background: Color, border: Color, icon: &str) -> Self {
        Self {
            foreground,
            background,
            border,
            icon: icon.into(),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    pub palette: Palette,
    pub tab_inactive: FrameStyle,
    pub tab_active: FrameStyle,
    pub tab_selected_muted: FrameStyle,
    pub nav_bar_border: Border,
    pub nav_bar_border_color: Color,
    pub header_border_color: Color,
    pub header_fill: Style,
    pub content_border: Border,
    pub content_border_color: Color,
    pub border_blend: Vec<Color>,
    pub footer: Style,
    pub footer_border: Border,
    pub footer_border_color: Color,
    pub footer_key: Style,
    pub footer_value: Style,
    pub footer_glow: Style,
    pub footer_fill: Style,
    pub breadcrumb: FrameStyle,
    pub breadcrumb_selected: FrameStyle,
    pub notif_info: NotificationStyle,
    pub notif_note: NotificationStyle,
    pub notif_tip: NotificationStyle,
    pub notif_important: NotificationStyle,
    pub notif_success: NotificationStyle,
    pub notif_warning: NotificationStyle,
    pub notif_caution: NotificationStyle,
    pub notif_error: NotificationStyle,
    pub notif_border: Border,
    pub modal_background: Color,
    pub modal_border: Border,
    pub modal_border_color: Color,
    pub modal_title: Style,
    pub text_primary: Style,
    pub text_secondary: Style,
    pub text_muted: Style,
    pub text_heading: Style,
    pub base_style: Style,
    pub content_style: Style,
    pub muted_style: Style,
    pub disabled_style: Style,
    pub accent_style: Style,
    pub card_style: FrameStyle,
    pub panel_style: FrameStyle,
    pub header_style: FrameStyle,
    pub label_style: FrameStyle,
    pub status_success: Style,
    pub status_warning: Style,
    pub status_error: Style,
    pub status_info: Style,
}
impl Theme {
    pub fn new(palette: Palette) -> Self {
        let p = palette.resolved();
        Self {
            tab_inactive: FrameStyle {
                text: Style::new().bg(p.tab_inactive_bg).fg(p.tab_inactive_fg),
                padding: Padding::new(2, 2, 0, 0),
                margin: Padding::new(0, 1, 0, 0),
                ..Default::default()
            },
            tab_active: FrameStyle {
                text: Style::new()
                    .bg(p.tab_focused_bg)
                    .fg(p.tab_focused_fg)
                    .add_modifier(Modifier::BOLD),
                padding: Padding::new(2, 2, 0, 0),
                margin: Padding::new(0, 1, 0, 0),
                ..Default::default()
            },
            tab_selected_muted: FrameStyle {
                text: Style::new().bg(p.tab_selected_bg).fg(p.tab_selected_fg),
                padding: Padding::new(2, 2, 0, 0),
                margin: Padding::new(0, 1, 0, 0),
                ..Default::default()
            },
            nav_bar_border: p.border,
            nav_bar_border_color: p.nav_bar_border_color,
            header_border_color: p.header_border_color,
            header_fill: Style::new().fg(p.header_fill_fg).bg(p.header_fill_bg),
            content_border: p.border,
            content_border_color: p.content_border_color,
            border_blend: if p.border_blend.contains(&Color::Reset) {
                Vec::new()
            } else {
                p.border_blend.to_vec()
            },
            footer: Style::new().fg(p.footer_value_color),
            footer_border: p.border,
            footer_border_color: p.footer_border_color,
            footer_key: Style::new()
                .fg(p.footer_key_color)
                .add_modifier(Modifier::BOLD),
            footer_value: Style::new().fg(p.footer_value_color),
            footer_glow: Style::new()
                .fg(p.key_press_highlight)
                .add_modifier(Modifier::BOLD),
            footer_fill: Style::new().fg(p.footer_fill_fg).bg(p.footer_fill_bg),
            breadcrumb: FrameStyle {
                text: Style::new().bg(p.breadcrumb_bg).fg(p.breadcrumb_fg),
                padding: Padding::new(2, 2, 0, 0),
                margin: Padding::new(0, 1, 0, 0),
                ..Default::default()
            },
            breadcrumb_selected: FrameStyle {
                text: Style::new()
                    .bg(p.breadcrumb_selected_bg)
                    .fg(p.breadcrumb_selected_fg),
                padding: Padding::new(2, 2, 0, 0),
                margin: Padding::new(0, 1, 0, 0),
                ..Default::default()
            },
            notif_info: NotificationStyle::new(p.fg1, p.notif_bg, p.secondary, &p.icon_info),
            notif_note: NotificationStyle::new(p.info, p.notif_bg, p.info, &p.icon_note),
            notif_tip: NotificationStyle::new(p.success, p.notif_bg, p.success, &p.icon_tip),
            notif_important: NotificationStyle::new(
                p.accent,
                p.notif_bg,
                p.accent,
                &p.icon_important,
            ),
            notif_success: NotificationStyle::new(
                p.success,
                p.notif_bg,
                p.success,
                &p.icon_success,
            ),
            notif_warning: NotificationStyle::new(
                p.warning,
                p.notif_bg,
                p.warning,
                &p.icon_warning,
            ),
            notif_caution: NotificationStyle::new(
                p.warning,
                p.notif_bg,
                p.warning,
                &p.icon_caution,
            ),
            notif_error: NotificationStyle::new(p.error, p.notif_bg, p.error, &p.icon_error),
            notif_border: p.border,
            modal_background: p.modal_bg,
            modal_border: p.modal_border,
            modal_border_color: p.modal_border_color,
            modal_title: Style::new()
                .fg(p.modal_title_color)
                .add_modifier(Modifier::BOLD),
            text_primary: Style::new().fg(p.fg1),
            text_secondary: Style::new().fg(p.fg2),
            text_muted: Style::new().fg(p.fg3),
            text_heading: Style::new().fg(p.fg0).add_modifier(Modifier::BOLD),
            base_style: Style::new().fg(p.fg0).bg(p.bg0),
            content_style: Style::new().fg(p.fg1).bg(p.bg0),
            muted_style: Style::new().fg(p.fg2).bg(p.bg0),
            disabled_style: Style::new().fg(p.fg3).bg(p.bg0),
            accent_style: Style::new().fg(p.hero).bg(p.bg0),
            card_style: FrameStyle {
                text: Style::new().fg(p.fg1).bg(p.bg1),
                padding: Padding::new(2, 2, 1, 1),
                border_style: Style::new().fg(p.bg3),
                border: p.border,
                ..Default::default()
            },
            panel_style: FrameStyle {
                text: Style::new().fg(p.fg1).bg(p.bg0),
                padding: Padding::new(2, 2, 1, 1),
                border_style: Style::new().fg(p.primary),
                border: Border::Rounded,
                ..Default::default()
            },
            header_style: FrameStyle {
                text: Style::new()
                    .fg(p.fg0)
                    .bg(p.bg0)
                    .add_modifier(Modifier::BOLD),
                padding: Padding::new(0, 0, 0, 1),
                margin: Padding::new(0, 0, 0, 1),
                border_style: Style::new().fg(p.primary),
                border: Border::Plain,
                sides: Borders::BOTTOM,
                ..Default::default()
            },
            label_style: FrameStyle {
                text: Style::new().fg(p.header_fill_fg).bg(p.primary),
                padding: Padding::new(1, 1, 0, 0),
                ..Default::default()
            },
            status_success: Style::new().fg(p.success).bg(p.bg0),
            status_warning: Style::new().fg(p.warning).bg(p.bg0),
            status_error: Style::new().fg(p.error).bg(p.bg0),
            status_info: Style::new().fg(p.info).bg(p.bg0),
            palette: p,
        }
    }
    pub fn name(&self) -> &str {
        &self.palette.name
    }
    pub fn is_dark(&self) -> bool {
        is_dark(self.palette.bg0)
    }
    pub fn key_glow_color(&self) -> Color {
        self.palette.key_press_highlight
    }
}
pub fn all_themes() -> &'static [Theme] {
    static REGISTRY: LazyLock<Vec<Theme>> =
        LazyLock::new(|| all_palettes().iter().cloned().map(Theme::new).collect());
    &REGISTRY
}
pub fn theme_by_name(name: &str) -> Option<&'static Theme> {
    all_themes().iter().find(|t| t.name() == name)
}
pub fn counterpart(theme: &Theme) -> Option<&'static Theme> {
    let index = all_themes().iter().position(|t| std::ptr::eq(t, theme))?;
    let pairs = [(0, 1), (2, 5), (6, 9), (10, 12), (19, 20)];
    pairs.iter().find_map(|&(dark, light)| {
        if index == dark {
            Some(&all_themes()[light])
        } else if index == light {
            Some(&all_themes()[dark])
        } else {
            None
        }
    })
}
