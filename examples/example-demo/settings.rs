use super::*;
type App = TabApp<State, Action>;
pub(super) fn reset_messages(m: &Model<State>) -> Vec<Msg<Action>> {
    let default_theme = &m.custom.themes[0];
    [
        (
            m.theme.name() != default_theme.name(),
            Msg::Theme(default_theme.clone()),
        ),
        (
            m.nav_position != NavPosition::Top,
            Msg::TogglePosition { left_width: 22 },
        ),
        (!m.nav_below_header, Msg::ToggleNavBelowHeader),
        (
            m.nav_mode != NavMode::Compact,
            Msg::SetMode(NavMode::Compact),
        ),
        (!m.nav_auto_hide, Msg::ToggleAutoHide),
        (
            m.nav_timeout != Duration::from_secs(2),
            Msg::SetNavTimeout(Duration::from_secs(2)),
        ),
        (
            m.tab_timeout != Duration::from_secs(2),
            Msg::SetTabTimeout(Duration::from_secs(2)),
        ),
        (m.header_height != 1, Msg::SetHeaderHeight(1)),
        (
            m.header_frame != Frame::None,
            Msg::SetHeaderFrame(Frame::None),
        ),
        (m.nav_border, Msg::ToggleNavBorder),
        (m.content_border, Msg::ToggleContentBorder),
        (m.footer_height != 2, Msg::SetFooterHeight(2)),
        (
            m.footer_frame != Frame::None,
            Msg::SetFooterFrame(Frame::None),
        ),
        (!m.key_glow, Msg::ToggleKeyGlow),
        (!m.terminal_colors, Msg::ToggleTerminalColors),
        (m.follows_background, Msg::Theme(default_theme.clone())),
    ]
    .into_iter()
    .filter_map(|(changed, msg)| changed.then_some(msg))
    .collect()
}
pub(super) fn defaults(app: &mut App, now: Duration) {
    for msg in reset_messages(&app.model) {
        app.update(msg, now);
    }
}
fn step<T: Copy + PartialEq>(all: &[T], value: T, d: i32) -> T {
    let pos = all.iter().position(|v| *v == value).unwrap_or(0) as i32;
    all[(pos + d).rem_euclid(all.len() as i32) as usize]
}
pub(super) fn adjust(app: &mut App, d: i32, now: Duration) {
    let m = &app.model;
    let frames = [Frame::None, Frame::Single, Frame::Double, Frame::Fill];
    let msg = match m.custom.setting {
        0 => Msg::CycleTheme(m.custom.themes.clone(), d),
        1 => Msg::TogglePosition { left_width: 22 },
        2 if m.nav_position == NavPosition::Top => Msg::ToggleNavBelowHeader,
        2 => return,
        3 => {
            let mode = step(
                &[
                    NavMode::Compact,
                    NavMode::Expanded,
                    NavMode::Path,
                    NavMode::Columns,
                ],
                m.nav_mode,
                d,
            );
            app.model.nav_height = if mode == NavMode::Expanded {
                app.depth() as u16 + 1
            } else {
                2
            };
            Msg::SetMode(mode)
        }
        4 => Msg::ToggleAutoHide,
        5 => Msg::AdjustNavTimeout(i64::from(d) * 1000),
        6 => Msg::AdjustTabTimeout(i64::from(d) * 500),
        7 => Msg::SetHeaderHeight((i32::from(m.header_height) + d).clamp(0, 5) as u16),
        8 => Msg::SetHeaderFrame(step(&frames, m.header_frame, d)),
        9 => Msg::ToggleNavBorder,
        10 => Msg::ToggleContentBorder,
        11 => Msg::SetFooterHeight((i32::from(m.footer_height) + d).clamp(0, 5) as u16),
        12 => Msg::SetFooterFrame(step(&frames, m.footer_frame, d)),
        13 => Msg::ToggleKeyGlow,
        14 => Msg::ToggleTerminalColors,
        _ if m.follows_background => Msg::Theme(Rc::new(m.theme.clone())),
        _ => {
            let selected = all_themes()
                .iter()
                .find(|theme| theme.name() == m.theme.name())
                .filter(|t| counterpart(t).is_some())
                .unwrap_or(&all_themes()[0]);
            let other = Rc::new(counterpart(selected).unwrap().clone());
            let selected = Rc::new(selected.clone());
            if selected.is_dark() {
                Msg::AdaptiveTheme(other, selected)
            } else {
                Msg::AdaptiveTheme(selected, other)
            }
        }
    };
    app.update(msg, now);
}
pub(super) fn row_window(current: usize, height: u16) -> (usize, usize) {
    let count = usize::from(height).clamp(1, 16);
    (current.saturating_sub(count / 2).min(16 - count), count)
}
fn height_label(h: u16) -> String {
    match h {
        0 => "Hidden".into(),
        1 => "1 line".into(),
        _ => format!("{h} lines"),
    }
}
fn frame_label(f: Frame) -> String {
    match f {
        Frame::Single => "Single line".into(),
        Frame::Double => "Double line".into(),
        _ => format!("{f:?}"),
    }
}
pub(super) fn values(m: &Model<State>) -> [String; 16] {
    let on = |v| String::from(if v { "On" } else { "Off" });
    [
        format!(
            "{} ({}/{})",
            m.theme.name(),
            m.custom.theme_index(&m.theme) + 1,
            m.custom.themes.len()
        ),
        format!("{:?}", m.nav_position),
        if m.nav_position == NavPosition::Left {
            "Sidebar"
        } else if m.nav_below_header {
            "Below header"
        } else {
            "Above header"
        }
        .into(),
        format!("{:?}", m.nav_mode),
        on(m.nav_auto_hide),
        format!("{:.1} s", m.nav_timeout.as_secs_f64()),
        format!("{:.1} s", m.tab_timeout.as_secs_f64()),
        height_label(m.header_height),
        frame_label(m.header_frame),
        on(m.nav_border),
        on(m.content_border),
        height_label(m.footer_height),
        frame_label(m.footer_frame),
        on(m.key_glow),
        on(m.terminal_colors),
        on(m.follows_background),
    ]
}
