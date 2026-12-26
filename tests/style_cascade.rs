use tuiframework::{
    ratatui::{
        style::{Color, Modifier, Style},
        widgets::{Borders, Padding},
    },
    styles::*,
};

fn base() -> Palette {
    Palette {
        bg0: rgb24(0x111100),
        bg1: rgb24(0x111101),
        bg3: rgb24(0x111103),
        fg0: rgb24(0xeeee00),
        fg1: rgb24(0xeeee01),
        fg2: rgb24(0xeeee02),
        fg3: rgb24(0xeeee03),
        purple: Color::Magenta,
        purple_dk: Color::LightMagenta,
        green: Color::Green,
        green_lt: Color::LightGreen,
        aqua: Color::Cyan,
        yellow: Color::Yellow,
        blue: Color::Blue,
        red: Color::Red,
        border: Border::Thick,
        ..Palette::default()
    }
}

#[test]
fn base_colors_resolve_navigation_text_and_component_styles() {
    let p = base();
    let t = Theme::new(p.clone());
    for (frame, fg, bg, bold) in [
        (&t.tab_active, p.bg0, p.purple, true),
        (&t.tab_selected_muted, p.bg0, p.purple_dk, false),
        (&t.tab_inactive, p.fg3, p.bg1, false),
        (&t.breadcrumb, p.bg0, p.aqua, false),
        (&t.breadcrumb_selected, p.bg0, p.purple, false),
    ] {
        assert_eq!((frame.text.fg, frame.text.bg), (Some(fg), Some(bg)));
        assert_eq!(frame.text.add_modifier.contains(Modifier::BOLD), bold);
        assert_eq!(frame.padding, Padding::horizontal(2));
        assert_eq!(frame.margin, Padding::new(0, 1, 0, 0));
    }
    for border in [
        t.nav_bar_border,
        t.content_border,
        t.footer_border,
        t.notif_border,
    ] {
        assert_eq!(border, p.border);
    }
    assert_eq!(
        (t.header_border_color, t.nav_bar_border_color),
        (p.purple, p.purple)
    );
    assert_eq!(
        (t.footer_border_color, t.content_border_color),
        (p.bg3, p.bg3)
    );
    assert_eq!(
        (t.modal_background, t.modal_border_color, t.modal_border),
        (p.bg0, p.purple, Border::Double)
    );
    for (style, fg, bold) in [
        (t.footer, p.fg2, false),
        (t.footer_key, p.purple, true),
        (t.footer_value, p.fg2, false),
        (t.footer_glow, p.green_lt, true),
        (t.modal_title, p.purple, true),
        (t.text_primary, p.fg1, false),
        (t.text_secondary, p.fg2, false),
        (t.text_muted, p.fg3, false),
        (t.text_heading, p.fg0, true),
    ] {
        assert_eq!(style.fg, Some(fg));
        assert_eq!(style.add_modifier.contains(Modifier::BOLD), bold);
    }
    for (style, fg) in [
        (t.base_style, p.fg0),
        (t.content_style, p.fg1),
        (t.muted_style, p.fg2),
        (t.disabled_style, p.fg3),
        (t.accent_style, p.purple),
        (t.status_success, p.green),
        (t.status_warning, p.yellow),
        (t.status_error, p.red),
        (t.status_info, p.aqua),
    ] {
        assert_eq!(style, Style::new().fg(fg).bg(p.bg0));
    }
    for (frame, bg, border, edge) in [
        (&t.card_style, p.bg1, p.border, p.bg3),
        (&t.panel_style, p.bg0, Border::Rounded, p.purple),
    ] {
        assert_eq!(frame.text, Style::new().fg(p.fg1).bg(bg));
        assert_eq!((frame.border, frame.border_style.fg), (border, Some(edge)));
        assert_eq!(frame.padding, Padding::new(2, 2, 1, 1));
    }
    assert_eq!(
        t.header_style.text,
        Style::new()
            .fg(p.fg0)
            .bg(p.bg0)
            .add_modifier(Modifier::BOLD)
    );
    assert_eq!(
        (
            t.header_style.border,
            t.header_style.sides,
            t.header_style.border_style.fg
        ),
        (Border::Plain, Borders::BOTTOM, Some(p.purple))
    );
    assert_eq!(t.header_style.margin, Padding::new(0, 0, 0, 1));
    assert_eq!(t.header_style.padding, t.header_style.margin);
    assert_eq!(t.label_style.text, Style::new().fg(p.bg0).bg(p.purple));
    assert_eq!(t.label_style.padding, Padding::horizontal(1));
}

#[test]
fn band_fills_follow_hero_and_respect_independent_overrides() {
    let mut p = base();
    for hero in [Color::Reset, Color::Red] {
        p.hero = hero;
        let t = Theme::new(p.clone());
        let expected =
            Style::new()
                .fg(p.bg0)
                .bg(if hero == Color::Reset { p.purple } else { hero });
        assert_eq!((t.header_fill, t.footer_fill), (expected, expected));
    }
    p.header_fill_bg = Color::Blue;
    p.header_fill_fg = Color::White;
    p.footer_fill_bg = Color::Green;
    p.footer_fill_fg = Color::Black;
    let t = Theme::new(p);
    assert_eq!(t.header_fill, Style::new().fg(Color::White).bg(Color::Blue));
    assert_eq!(
        t.footer_fill,
        Style::new().fg(Color::Black).bg(Color::Green)
    );
    for t in all_themes() {
        for band in [t.header_fill, t.footer_fill] {
            let bg = band.bg.unwrap();
            let ratio = contrast(band.fg.unwrap(), bg);
            assert!(
                ratio >= 3.0 && ratio >= contrast(t.palette.fg1, bg),
                "{}",
                t.name()
            );
        }
    }
}

#[test]
fn notification_levels_use_separate_foreground_background_border_and_icon() {
    let mut p = base();
    for custom in [false, true] {
        if custom {
            p.notif_bg = Color::DarkGray;
            p.secondary = Color::White;
            p.info = Color::LightCyan;
            p.success = Color::LightBlue;
            p.warning = Color::LightYellow;
            p.error = Color::LightRed;
            p.accent = Color::Black;
            p.icon_tip = "hint".into();
        }
        let theme = Theme::new(p.clone());
        let (info, success, accent, warning, error, secondary, tip) = if custom {
            (
                p.info,
                p.success,
                p.accent,
                p.warning,
                p.error,
                p.secondary,
                "hint",
            )
        } else {
            (p.aqua, p.green, p.aqua, p.yellow, p.red, p.blue, "💡 Tip:")
        };
        for (style, fg, border, icon) in [
            (&theme.notif_info, p.fg1, secondary, "💬 Info:"),
            (&theme.notif_note, info, info, "📌 Note:"),
            (&theme.notif_tip, success, success, tip),
            (&theme.notif_important, accent, accent, "❗ Important:"),
            (&theme.notif_success, success, success, "✅ Success:"),
            (&theme.notif_warning, warning, warning, "🔶 Warning:"),
            (&theme.notif_caution, warning, warning, "⛔ Caution:"),
            (&theme.notif_error, error, error, "❌ Error:"),
        ] {
            assert_eq!(
                (style.foreground, style.border, style.icon.as_str()),
                (fg, border, icon)
            );
            assert_eq!(style.background, if custom { p.notif_bg } else { p.bg0 });
        }
    }
}

#[test]
fn hex_contrast_errors_and_border_gradient() {
    assert_eq!(hex(Color::Reset), "");
    assert_eq!(hex(rgb24(0xbd93f9)), "#bd93f9");
    assert_eq!(hex(Color::Rgb(1, 2, 3)), "#010203");
    let (bg, fg, accent) = (rgb24(0x101418), rgb24(0xd7dde4), rgb24(0x7aa2f7));
    for (b, f, a) in [
        (bg, rgb24(0x40464d), accent),
        (bg, fg, rgb24(0x2a3038)),
        (Color::Reset, fg, accent),
        (bg, Color::Reset, accent),
        (bg, fg, Color::Reset),
    ] {
        assert!(palette_from(b, f, a).is_err());
        assert!(std::panic::catch_unwind(|| must_palette_from(b, f, a)).is_err());
    }
    assert_eq!(must_palette_from(bg, fg, accent).hero, accent);
    assert_eq!(contrast(Color::Black, Color::White), 21.0);
    assert_eq!(contrast(Color::White, Color::Black), 21.0);
    assert_eq!(contrast(accent, accent), 1.0);
    assert_eq!(contrast(Color::Reset, Color::White), 21.0);
    for ends in [
        [Color::Reset, Color::Reset],
        [Color::Red, Color::Reset],
        [Color::Red, Color::Blue],
    ] {
        let t = Theme::new(Palette {
            border_blend: ends,
            ..base()
        });
        assert_eq!(t.palette.border_blend, ends);
        if ends.contains(&Color::Reset) {
            assert!(t.border_blend.is_empty());
        } else {
            assert_eq!(t.border_blend, ends);
        }
    }
    assert!(all_themes().iter().all(|t| t.border_blend.is_empty()));
}

#[test]
fn semantic_and_component_overrides_reach_only_their_consumers() {
    let mut p = Palette {
        primary: rgb24(0xc00000),
        primary_dark: rgb24(0xc00001),
        accent: rgb24(0xc00003),
        header_border_color: rgb24(0xe00000),
        ..base()
    };
    let t = Theme::new(p.clone());
    assert_eq!(t.tab_active.text.bg, Some(p.primary));
    assert_eq!(t.tab_selected_muted.text.bg, Some(p.primary_dark));
    assert_eq!(t.nav_bar_border_color, p.primary);
    assert_eq!(t.footer_key.fg, Some(p.primary));
    assert_eq!(t.breadcrumb.text.bg, Some(p.accent));
    assert_eq!(t.breadcrumb_selected.text.bg, Some(p.primary));
    assert_eq!(t.modal_border_color, p.header_border_color);

    assert_eq!(t.modal_title.fg, Some(p.primary));
    assert_eq!(t.notif_important.border, p.accent);
    assert_eq!(t.label_style.text.bg, Some(p.primary));
    assert_eq!(t.accent_style.fg, Some(p.purple));
    p.tab_focused_fg = rgb24(1);
    p.tab_focused_bg = rgb24(2);
    p.tab_selected_fg = rgb24(3);
    p.tab_selected_bg = rgb24(4);
    p.tab_inactive_fg = rgb24(5);
    p.tab_inactive_bg = rgb24(6);
    p.nav_bar_border_color = rgb24(7);
    p.content_border_color = rgb24(8);
    p.footer_border_color = rgb24(9);
    p.footer_value_color = rgb24(10);
    p.footer_key_color = rgb24(11);
    p.key_press_highlight = rgb24(12);
    p.breadcrumb_fg = rgb24(13);
    p.breadcrumb_bg = rgb24(14);
    p.breadcrumb_selected_fg = rgb24(15);
    p.breadcrumb_selected_bg = rgb24(16);
    p.modal_bg = rgb24(17);
    p.modal_border = Border::Thick;
    p.modal_border_color = rgb24(18);
    p.modal_title_color = rgb24(19);
    let t = Theme::new(p.clone());
    for (frame, fg, bg) in [
        (&t.tab_active, p.tab_focused_fg, p.tab_focused_bg),
        (&t.tab_selected_muted, p.tab_selected_fg, p.tab_selected_bg),
        (&t.tab_inactive, p.tab_inactive_fg, p.tab_inactive_bg),
        (&t.breadcrumb, p.breadcrumb_fg, p.breadcrumb_bg),
        (
            &t.breadcrumb_selected,
            p.breadcrumb_selected_fg,
            p.breadcrumb_selected_bg,
        ),
    ] {
        assert_eq!((frame.text.fg, frame.text.bg), (Some(fg), Some(bg)));
    }
    assert_eq!(
        (
            t.nav_bar_border_color,
            t.header_border_color,
            t.content_border_color,
            t.footer_border_color
        ),
        (
            p.nav_bar_border_color,
            p.header_border_color,
            p.content_border_color,
            p.footer_border_color
        )
    );
    assert_eq!(
        (t.footer.fg, t.footer_value.fg),
        (Some(p.footer_value_color), Some(p.footer_value_color))
    );
    assert_eq!(
        (t.footer_key.fg, t.footer_glow.fg),
        (Some(p.footer_key_color), Some(p.key_press_highlight))
    );
    assert_eq!(
        (
            t.modal_background,
            t.modal_border,
            t.modal_border_color,
            t.modal_title.fg
        ),
        (
            p.modal_bg,
            p.modal_border,
            p.modal_border_color,
            Some(p.modal_title_color)
        )
    );
}

#[test]
fn explicit_semantic_colors_survive_theme_resolution_and_copy() {
    let p = Palette {
        hero: rgb24(1),
        hero_dk: rgb24(2),
        primary: rgb24(3),
        primary_dark: rgb24(4),
        secondary: rgb24(5),
        accent: rgb24(6),
        success: rgb24(7),
        warning: rgb24(8),
        error: rgb24(9),
        info: rgb24(10),
        ..base()
    };
    let t = Theme::new(p.clone());
    assert_eq!(
        [
            t.palette.hero,
            t.palette.hero_dk,
            t.palette.primary,
            t.palette.primary_dark,
            t.palette.secondary,
            t.palette.accent,
            t.palette.success,
            t.palette.warning,
            t.palette.error,
            t.palette.info
        ],
        [
            p.hero,
            p.hero_dk,
            p.primary,
            p.primary_dark,
            p.secondary,
            p.accent,
            p.success,
            p.warning,
            p.error,
            p.info
        ]
    );
    assert_eq!(t.accent_style.fg, Some(p.hero));
    assert_eq!(t.panel_style.border_style.fg, Some(p.primary));
    assert_eq!(t.header_style.border_style.fg, Some(p.primary));
    assert_eq!(t.label_style.text.bg, Some(p.primary));
    for (style, color) in [
        (t.status_success, p.success),
        (t.status_warning, p.warning),
        (t.status_error, p.error),
        (t.status_info, p.info),
    ] {
        assert_eq!(style.fg, Some(color));
    }
    let full = t.palette;
    assert_eq!(Theme::new(full.clone()).palette, full);
}

#[test]
fn custom_theme_example_resolves_base_and_hero_without_mutating_the_palette() {
    let p = Palette {
        name: "Mine".into(),
        purple: rgb24(0xbb9af7),
        green: rgb24(0x9ece6a),
        aqua: rgb24(0x7dcfff),
        ..base()
    };
    let t = Theme::new(p.clone());
    assert_eq!(t.name(), "Mine");
    assert_eq!(
        [
            t.palette.hero,
            t.palette.primary,
            t.palette.success,
            t.palette.info
        ],
        [p.purple, p.purple, p.green, p.aqua]
    );
    assert_eq!(
        [
            t.palette.hero_dk,
            t.palette.primary_dark,
            t.palette.secondary,
            t.palette.accent,
            t.palette.warning,
            t.palette.error
        ],
        [p.purple_dk, p.purple_dk, p.blue, p.aqua, p.yellow, p.red]
    );
    assert_eq!(p.primary, Color::Reset);
    let custom = Theme::new(Palette {
        hero: Color::Blue,
        hero_dk: Color::LightBlue,
        ..p
    });
    assert_eq!(custom.tab_active.text.bg, Some(Color::Blue));
    assert_eq!(custom.tab_selected_muted.text.bg, Some(Color::LightBlue));
    assert_eq!(custom.accent_style.fg, Some(Color::Blue));
    assert_eq!(custom.header_border_color, Color::Blue);
    let original = palette_by_name("Dracula").unwrap();
    let t = Theme::new(original.clone());
    assert_eq!(
        [
            t.palette.primary,
            t.palette.secondary,
            t.palette.success,
            t.palette.error
        ],
        [original.hero, original.blue, original.green, original.red]
    );
    let override_palette = Palette {
        primary: rgb24(0x123456),
        ..original.clone()
    };
    assert_eq!(
        Theme::new(override_palette).palette.primary,
        rgb24(0x123456)
    );
    assert_eq!(original.primary, Color::Reset);
}

fn check_base_colors(p: &Palette) {
    assert!(!p.name.is_empty());
    assert_ne!(p.border, Border::None);
    assert!(![
        p.bg0,
        p.bg1,
        p.bg2,
        p.bg3,
        p.fg0,
        p.fg1,
        p.fg2,
        p.fg3,
        p.gray,
        p.gray_lt,
        p.gray_dk,
        p.red,
        p.red_lt,
        p.red_dk,
        p.orange,
        p.orange_lt,
        p.orange_dk,
        p.green,
        p.green_lt,
        p.green_dk,
        p.yellow,
        p.yellow_lt,
        p.yellow_dk,
        p.blue,
        p.blue_lt,
        p.blue_dk,
        p.purple,
        p.purple_lt,
        p.purple_dk,
        p.pink,
        p.pink_lt,
        p.pink_dk,
        p.aqua,
        p.aqua_lt,
        p.aqua_dk
    ]
    .contains(&Color::Reset));
}

fn check_rendered_colors(t: &Theme) {
    for color in [
        t.nav_bar_border_color,
        t.header_border_color,
        t.content_border_color,
        t.footer_border_color,
        t.modal_background,
        t.modal_border_color,
    ] {
        assert_ne!(color, Color::Reset);
    }
    for n in [
        &t.notif_info,
        &t.notif_note,
        &t.notif_tip,
        &t.notif_important,
        &t.notif_success,
        &t.notif_warning,
        &t.notif_caution,
        &t.notif_error,
    ] {
        assert!(![n.foreground, n.background, n.border].contains(&Color::Reset));
        assert!(!n.icon.is_empty());
    }
    for style in [
        t.tab_inactive.text,
        t.tab_active.text,
        t.tab_selected_muted.text,
        t.breadcrumb.text,
        t.breadcrumb_selected.text,
        t.footer,
        t.footer_key,
        t.footer_value,
        t.footer_glow,
        t.footer_fill,
        t.header_fill,
        t.base_style,
        t.content_style,
        t.muted_style,
        t.disabled_style,
        t.accent_style,
        t.card_style.text,
        t.panel_style.text,
        t.header_style.text,
        t.label_style.text,
        t.status_success,
        t.status_warning,
        t.status_error,
        t.status_info,
        t.modal_title,
        t.text_primary,
        t.text_secondary,
        t.text_muted,
        t.text_heading,
    ] {
        assert!(style.fg.is_some_and(|c| c != Color::Reset));
    }
}

#[test]
fn built_in_and_generated_palettes_make_readable_complete_themes() {
    for p in all_palettes() {
        check_base_colors(p);
    }
    for t in all_themes() {
        check_rendered_colors(t);
    }
    for (dark, bg, fg, accent) in [
        (true, 0x101418, 0xd7dde4, 0x7aa2f7),
        (false, 0xfafafa, 0x24292f, 0x0969da),
    ] {
        let (bg, fg, accent) = (rgb24(bg), rgb24(fg), rgb24(accent));
        let p = palette_from(bg, fg, accent).unwrap();
        check_base_colors(&p);
        assert_eq!(
            (p.name.as_str(), p.border, p.bg0, p.fg1, p.hero, p.purple),
            ("Custom", Border::Rounded, bg, fg, accent, accent)
        );
        for (color, min) in [
            (p.fg0, 4.5),
            (p.fg1, 4.5),
            (p.fg2, 4.5),
            (p.fg3, 3.0),
            (p.red, 3.0),
            (p.orange, 3.0),
            (p.green, 3.0),
            (p.yellow, 3.0),
            (p.blue, 3.0),
            (p.pink, 3.0),
            (p.aqua, 3.0),
        ] {
            assert!(contrast(color, bg) >= min);
        }
        assert!(
            contrast(p.fg0, bg) >= contrast(p.fg1, bg)
                && contrast(p.fg2, bg) >= contrast(p.fg3, bg)
        );
        let (low, high) = (contrast(p.bg1, bg), contrast(p.bg3, bg));
        assert!(low > 1.0 && high > low && high <= 3.0);
        let t = Theme::new(p);
        assert_eq!(t.is_dark(), dark);
        check_rendered_colors(&t);
        for fill in [t.header_fill, t.footer_fill] {
            let ratio = contrast(fill.fg.unwrap(), fill.bg.unwrap());
            assert!(ratio >= 3.0 && ratio >= contrast(fg, fill.bg.unwrap()));
        }
    }
}

#[test]
fn unset_fields_resolve_once_and_explicit_notification_icons_survive() {
    let p = base();
    let expected = Palette {
        hero: p.purple,
        hero_dk: p.purple_dk,
        primary: p.purple,
        primary_dark: p.purple_dk,
        secondary: p.blue,
        accent: p.aqua,
        success: p.green,
        warning: p.yellow,
        error: p.red,
        info: p.aqua,
        tab_focused_bg: p.purple,
        tab_focused_fg: p.bg0,
        tab_selected_bg: p.purple_dk,
        tab_selected_fg: p.bg0,
        tab_inactive_bg: p.bg1,
        tab_inactive_fg: p.fg3,
        nav_bar_border_color: p.purple,
        header_border_color: p.purple,
        content_border_color: p.bg3,
        footer_border_color: p.bg3,
        footer_key_color: p.purple,
        footer_value_color: p.fg2,
        key_press_highlight: p.green_lt,
        header_fill_bg: p.purple,
        header_fill_fg: p.bg0,
        footer_fill_bg: p.purple,
        footer_fill_fg: p.bg0,
        breadcrumb_bg: p.aqua,
        breadcrumb_fg: p.bg0,
        breadcrumb_selected_bg: p.purple,
        breadcrumb_selected_fg: p.bg0,
        modal_bg: p.bg0,
        modal_border_color: p.purple,
        modal_title_color: p.purple,
        modal_border: Border::Double,
        notif_bg: p.bg0,
        icon_info: "💬 Info:".into(),
        icon_note: "📌 Note:".into(),
        icon_tip: "💡 Tip:".into(),
        icon_important: "❗ Important:".into(),
        icon_success: "✅ Success:".into(),
        icon_warning: "🔶 Warning:".into(),
        icon_caution: "⛔ Caution:".into(),
        icon_error: "❌ Error:".into(),
        ..p.clone()
    };
    assert_eq!(Theme::new(p).palette, expected);
    let custom = Palette {
        icon_info: "a".into(),
        icon_note: "b".into(),
        icon_tip: "c".into(),
        icon_important: "d".into(),
        icon_success: "e".into(),
        icon_warning: "f".into(),
        icon_caution: "g".into(),
        icon_error: "h".into(),
        ..expected
    };
    let t = Theme::new(custom.clone());
    assert_eq!(t.palette, custom);
    assert_eq!(
        [
            t.notif_info.icon,
            t.notif_note.icon,
            t.notif_tip.icon,
            t.notif_important.icon,
            t.notif_success.icon,
            t.notif_warning.icon,
            t.notif_caution.icon,
            t.notif_error.icon
        ],
        ["a", "b", "c", "d", "e", "f", "g", "h"]
    );
}
