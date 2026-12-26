use super::*;
type App = TabApp<State, Action>;
pub(super) fn defaults(app: &mut App, now: Duration) {
    let m = &mut app.model;
    m.header_height = 1;
    m.footer_height = 2;
    m.nav_height = 2;
    m.header_frame = Frame::None;
    m.footer_frame = Frame::None;
    m.nav_below_header = true;
    m.nav_auto_hide = true;
    m.nav_timeout = Duration::from_secs(2);
    m.tab_timeout = m.nav_timeout;
    m.content_border = false;
    m.nav_border = false;
    m.key_glow = true;
    m.terminal_colors = true;
    app.side_width = 22;
    app.set_position(NavPosition::Top);
    app.set_mode(NavMode::Compact);
    app.update(Msg::Theme(app.model.custom.themes[0].clone()), now);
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
pub(super) fn values(m: &Model<State>) -> [String; 16] {
    let on = |v| String::from(if v { "on" } else { "off" });
    [
        m.theme.name().into(),
        format!("{:?}", m.nav_position),
        if m.nav_below_header { "below" } else { "above" }.into(),
        format!("{:?}", m.nav_mode),
        on(m.nav_auto_hide),
        format!("{:?}", m.nav_timeout),
        format!("{:?}", m.tab_timeout),
        m.header_height.to_string(),
        format!("{:?}", m.header_frame),
        on(m.nav_border),
        on(m.content_border),
        m.footer_height.to_string(),
        format!("{:?}", m.footer_frame),
        on(m.key_glow),
        on(m.terminal_colors),
        on(m.follows_background),
    ]
}
