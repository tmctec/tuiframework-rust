use std::rc::Rc;
use tuiframework::{
    overlays::{notification_config, Level},
    styles::theme_by_name,
    tabapp::{Msg, TabApp},
};
#[test]
fn theme_applies_to_all_app_components_and_notification_defaults() {
    let mut app = TabApp::<(), ()>::default();
    let theme = theme_by_name("Gruvbox").unwrap();
    app.update(Msg::Theme(Rc::new(theme.clone())), Default::default());
    let active = &app.model.theme;
    assert_eq!(active, theme);
    assert_eq!(app.model.content_background, Some(theme.palette.bg0));
    let config = notification_config().read().unwrap();
    assert_eq!(config.level_style(Level::Info as isize), &theme.notif_info);
    assert_eq!(
        config.level_style(Level::Error as isize),
        &theme.notif_error
    );
}
