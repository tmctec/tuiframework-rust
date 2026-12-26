mod support;
use serde_json::Value;
use std::{cell::Cell as Counter, rc::Rc, time::Duration};
use tuiframework::{
    adapters::{Clock, ManualClock},
    overlays::*,
    page::Page,
    ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::{Color, Modifier},
        widgets::Padding,
    },
    styles::*,
};

fn check_border(border: Border, want: &Value) {
    let s = border.symbols();
    for (k, v) in [
        ("Top", s.horizontal_top),
        ("Bottom", s.horizontal_bottom),
        ("Left", s.vertical_left),
        ("Right", s.vertical_right),
        ("TopLeft", s.top_left),
        ("BottomLeft", s.bottom_left),
        ("TopRight", s.top_right),
        ("BottomRight", s.bottom_right),
    ] {
        assert_eq!(want[k], v, "{k} for {border:?}");
    }
}
fn check_fields(p: &Palette, want: &serde_json::Value) {
    assert_eq!(p.name, want["Name"]);
    assert_eq!(hex(p.bg0), want["Bg0"], "{} Bg0", p.name);
    assert_eq!(hex(p.bg1), want["Bg1"], "{} Bg1", p.name);
    assert_eq!(hex(p.bg2), want["Bg2"], "{} Bg2", p.name);
    assert_eq!(hex(p.bg3), want["Bg3"], "{} Bg3", p.name);
    assert_eq!(hex(p.fg0), want["Fg0"], "{} Fg0", p.name);
    assert_eq!(hex(p.fg1), want["Fg1"], "{} Fg1", p.name);
    assert_eq!(hex(p.fg2), want["Fg2"], "{} Fg2", p.name);
    assert_eq!(hex(p.fg3), want["Fg3"], "{} Fg3", p.name);
    assert_eq!(hex(p.gray), want["Gray"], "{} Gray", p.name);
    assert_eq!(hex(p.gray_lt), want["GrayLt"], "{} GrayLt", p.name);
    assert_eq!(hex(p.gray_dk), want["GrayDk"], "{} GrayDk", p.name);
    assert_eq!(hex(p.red), want["Red"], "{} Red", p.name);
    assert_eq!(hex(p.red_lt), want["RedLt"], "{} RedLt", p.name);
    assert_eq!(hex(p.red_dk), want["RedDk"], "{} RedDk", p.name);
    assert_eq!(hex(p.orange), want["Orange"], "{} Orange", p.name);
    assert_eq!(hex(p.orange_lt), want["OrangeLt"], "{} OrangeLt", p.name);
    assert_eq!(hex(p.orange_dk), want["OrangeDk"], "{} OrangeDk", p.name);
    assert_eq!(hex(p.green), want["Green"], "{} Green", p.name);
    assert_eq!(hex(p.green_lt), want["GreenLt"], "{} GreenLt", p.name);
    assert_eq!(hex(p.green_dk), want["GreenDk"], "{} GreenDk", p.name);
    assert_eq!(hex(p.yellow), want["Yellow"], "{} Yellow", p.name);
    assert_eq!(hex(p.yellow_lt), want["YellowLt"], "{} YellowLt", p.name);
    assert_eq!(hex(p.yellow_dk), want["YellowDk"], "{} YellowDk", p.name);
    assert_eq!(hex(p.blue), want["Blue"], "{} Blue", p.name);
    assert_eq!(hex(p.blue_lt), want["BlueLt"], "{} BlueLt", p.name);
    assert_eq!(hex(p.blue_dk), want["BlueDk"], "{} BlueDk", p.name);
    assert_eq!(hex(p.purple), want["Purple"], "{} Purple", p.name);
    assert_eq!(hex(p.purple_lt), want["PurpleLt"], "{} PurpleLt", p.name);
    assert_eq!(hex(p.purple_dk), want["PurpleDk"], "{} PurpleDk", p.name);
    assert_eq!(hex(p.pink), want["Pink"], "{} Pink", p.name);
    assert_eq!(hex(p.pink_lt), want["PinkLt"], "{} PinkLt", p.name);
    assert_eq!(hex(p.pink_dk), want["PinkDk"], "{} PinkDk", p.name);
    assert_eq!(hex(p.aqua), want["Aqua"], "{} Aqua", p.name);
    assert_eq!(hex(p.aqua_lt), want["AquaLt"], "{} AquaLt", p.name);
    assert_eq!(hex(p.aqua_dk), want["AquaDk"], "{} AquaDk", p.name);
    assert_eq!(hex(p.hero), want["Hero"], "{} Hero", p.name);
    assert_eq!(hex(p.hero_dk), want["HeroDk"], "{} HeroDk", p.name);
    assert_eq!(hex(p.primary), want["Primary"], "{} Primary", p.name);
    assert_eq!(
        hex(p.primary_dark),
        want["PrimaryDark"],
        "{} PrimaryDark",
        p.name
    );
    assert_eq!(hex(p.secondary), want["Secondary"], "{} Secondary", p.name);
    assert_eq!(hex(p.accent), want["Accent"], "{} Accent", p.name);
    assert_eq!(hex(p.success), want["Success"], "{} Success", p.name);
    assert_eq!(hex(p.warning), want["Warning"], "{} Warning", p.name);
    assert_eq!(hex(p.error), want["Error"], "{} Error", p.name);
    assert_eq!(hex(p.info), want["Info"], "{} Info", p.name);
    assert_eq!(
        hex(p.tab_focused_bg),
        want["TabFocusedBg"],
        "{} TabFocusedBg",
        p.name
    );
    assert_eq!(
        hex(p.tab_focused_fg),
        want["TabFocusedFg"],
        "{} TabFocusedFg",
        p.name
    );
    assert_eq!(
        hex(p.tab_selected_bg),
        want["TabSelectedBg"],
        "{} TabSelectedBg",
        p.name
    );
    assert_eq!(
        hex(p.tab_selected_fg),
        want["TabSelectedFg"],
        "{} TabSelectedFg",
        p.name
    );
    assert_eq!(
        hex(p.tab_inactive_bg),
        want["TabInactiveBg"],
        "{} TabInactiveBg",
        p.name
    );
    assert_eq!(
        hex(p.tab_inactive_fg),
        want["TabInactiveFg"],
        "{} TabInactiveFg",
        p.name
    );
    assert_eq!(
        hex(p.nav_bar_border_color),
        want["NavBarBorderColor"],
        "{} NavBarBorderColor",
        p.name
    );
    assert_eq!(
        hex(p.header_border_color),
        want["HeaderBorderColor"],
        "{} HeaderBorderColor",
        p.name
    );
    assert_eq!(
        hex(p.content_border_color),
        want["ContentBorderColor"],
        "{} ContentBorderColor",
        p.name
    );
    assert_eq!(
        hex(p.footer_border_color),
        want["FooterBorderColor"],
        "{} FooterBorderColor",
        p.name
    );
    assert_eq!(
        hex(p.footer_key_color),
        want["FooterKeyColor"],
        "{} FooterKeyColor",
        p.name
    );
    assert_eq!(
        hex(p.footer_value_color),
        want["FooterValueColor"],
        "{} FooterValueColor",
        p.name
    );
    assert_eq!(
        hex(p.key_press_highlight),
        want["KeyPressHighlight"],
        "{} KeyPressHighlight",
        p.name
    );
    assert_eq!(
        hex(p.header_fill_bg),
        want["HeaderFillBg"],
        "{} HeaderFillBg",
        p.name
    );
    assert_eq!(
        hex(p.header_fill_fg),
        want["HeaderFillFg"],
        "{} HeaderFillFg",
        p.name
    );
    assert_eq!(
        hex(p.footer_fill_bg),
        want["FooterFillBg"],
        "{} FooterFillBg",
        p.name
    );
    assert_eq!(
        hex(p.footer_fill_fg),
        want["FooterFillFg"],
        "{} FooterFillFg",
        p.name
    );
    assert_eq!(
        hex(p.breadcrumb_bg),
        want["BreadcrumbBg"],
        "{} BreadcrumbBg",
        p.name
    );
    assert_eq!(
        hex(p.breadcrumb_fg),
        want["BreadcrumbFg"],
        "{} BreadcrumbFg",
        p.name
    );
    assert_eq!(
        hex(p.breadcrumb_selected_bg),
        want["BreadcrumbSelectedBg"],
        "{} BreadcrumbSelectedBg",
        p.name
    );
    assert_eq!(
        hex(p.breadcrumb_selected_fg),
        want["BreadcrumbSelectedFg"],
        "{} BreadcrumbSelectedFg",
        p.name
    );
    assert_eq!(hex(p.modal_bg), want["ModalBg"], "{} ModalBg", p.name);
    assert_eq!(
        hex(p.modal_border_color),
        want["ModalBorderColor"],
        "{} ModalBorderColor",
        p.name
    );
    assert_eq!(
        hex(p.modal_title_color),
        want["ModalTitleColor"],
        "{} ModalTitleColor",
        p.name
    );
    assert_eq!(hex(p.notif_bg), want["NotifBg"], "{} NotifBg", p.name);
    check_border(p.border, &want["Border"]);
    check_border(p.modal_border, &want["ModalBorder"]);
    assert_eq!(
        p.border_blend.map(hex),
        [
            want["BorderBlend"][0].as_str().unwrap(),
            want["BorderBlend"][1].as_str().unwrap()
        ]
    );
    assert_eq!(p.icon_info, want["IconInfo"]);
    assert_eq!(p.icon_note, want["IconNote"]);
    assert_eq!(p.icon_tip, want["IconTip"]);
    assert_eq!(p.icon_important, want["IconImportant"]);
    assert_eq!(p.icon_success, want["IconSuccess"]);
    assert_eq!(p.icon_warning, want["IconWarning"]);
    assert_eq!(p.icon_caution, want["IconCaution"]);
    assert_eq!(p.icon_error, want["IconError"]);
}
#[test]
fn all_palettes_match_the_live_registry() {
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../conformance/fixtures/palettes.json")).unwrap();
    assert_eq!(expected.len(), 22);
    assert_eq!(all_themes().len(), 22);
    for (want, t) in expected.iter().zip(all_themes()) {
        check_fields(&t.palette, want);
        for (field, value) in want.as_object().unwrap() {
            match field.as_str() {
                "BorderBlend" => (),
                "Border" | "ModalBorder" => assert!(!value["Top"].as_str().unwrap().is_empty()),
                _ => assert!(!value.as_str().unwrap().is_empty(), "{} {field}", t.name()),
            }
        }
        assert!(std::ptr::eq(theme_by_name(t.name()).unwrap(), t));
        assert_eq!(
            palette_by_name(t.name()).unwrap().clone().resolved(),
            t.palette
        );
        assert_eq!(t.tab_active.text.fg, Some(t.palette.tab_focused_fg));
        assert_eq!(t.tab_active.padding, Padding::horizontal(2));
        assert_eq!(t.modal_background, t.palette.modal_bg);
        assert_eq!(t.footer_glow.fg, Some(t.key_glow_color()));
        if let Some(other) = counterpart(t) {
            assert_ne!(other.is_dark(), t.is_dark());
            assert_eq!(counterpart(other), Some(t));
        }
        support::observation::record(want);
    }
    assert!(theme_by_name("dracula").is_none());
    assert!(palette_by_name("absent").is_none());
    assert!(counterpart(&all_themes()[0].clone()).is_none());
}
#[test]
fn derived_colors_overrides_and_contrast_errors() {
    for s in presentation_cases()
        .iter()
        .filter(|s| s["case"] == "presentation/derived")
    {
        let st = &s["state"];
        let seed = st["seed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().parse::<Color>().unwrap())
            .collect::<Vec<_>>();
        let p = must_palette_from(seed[0], seed[1], seed[2]);
        for (k, c) in [
            ("bg1", p.bg1),
            ("bg2", p.bg2),
            ("bg3", p.bg3),
            ("fg0", p.fg0),
            ("fg2", p.fg2),
            ("fg3", p.fg3),
            ("gray", p.gray),
            ("hero_dk", p.hero_dk),
            ("red_lt", p.red_lt),
            ("pink_dk", p.pink_dk),
        ] {
            assert_eq!(hex(c), st[k], "{k}");
        }
        support::observation::record(s);
    }
    assert_eq!(contrast(Color::Black, Color::White), 21.);
    assert!(matches!(
        palette_from(Color::Reset, Color::White, Color::Green),
        Err(LowContrast::Unset)
    ));
    assert!(matches!(
        palette_from(Color::Black, Color::Black, Color::White),
        Err(LowContrast::Text(_))
    ));
    assert!(matches!(
        palette_from(Color::Black, Color::White, Color::Black),
        Err(LowContrast::Accent(_))
    ));
    let mut p = palette_by_name("Dracula").unwrap().clone();
    p.primary = Color::Red;
    p.tab_focused_fg = Color::Blue;
    p.icon_warning = "!".into();
    p.modal_border = Border::Hidden;
    p.border_blend = [Color::White, Color::Reset];
    let t = Theme::new(p.clone());
    assert_eq!(t.palette.header_fill_bg, Color::Red);
    assert_eq!(t.tab_active.text.fg, Some(Color::Blue));
    assert_eq!(t.notif_warning.icon, "!");
    assert_eq!(t.modal_border, Border::Hidden);
    assert!(t.border_blend.is_empty());
    p.border_blend[1] = Color::Red;
    assert_eq!(Theme::new(p).border_blend, [Color::White, Color::Red]);
}
fn presentation_cases() -> Vec<Value> {
    serde_json::from_str(include_str!("../conformance/fixtures/presentation.json")).unwrap()
}
#[test]
fn modal_and_notification_match_go_over_wide_text_on_resize() {
    let mut modal = Overlay::<()>::modal();
    modal
        .set_title("確認")
        .set_exit_key("esc")
        .set_content("e\u{301} body")
        .set_width_pct(50)
        .set_height_pct(60);
    let mut notice =
        Overlay::<()>::notification("界", Level::Warning, &NotificationSettings::default());
    notice.set_width(17);
    let mut buf = Buffer::empty(Rect::default());
    for s in presentation_cases()
        .iter()
        .filter(|s| s["case"] == "presentation/modal" || s["case"] == "presentation/notification")
    {
        let w = s["width"].as_u64().unwrap() as u16;
        let h = s["height"].as_u64().unwrap() as u16;
        let bg = rgb24(0x13191f);
        let popup = if s["case"] == "presentation/modal" {
            let area = Rect::new(0, 0, w, h);
            buf = Buffer::empty(area);
            let text = format!("\x1b[38;2;130;170;255m{}", "界".repeat(w as usize / 2));
            Canvas::new()
                .reset(w, h, bg)
                .draw(&vec![text; h as usize], 0, 0, w, h, bg)
                .render(area, &mut buf);
            &modal
        } else {
            &notice
        };
        let visible = popup.render(buf.area, &mut buf, bg);
        for (k, n) in [
            ("x", visible.x),
            ("y", visible.y),
            ("width", visible.width),
            ("height", visible.height),
        ] {
            assert_eq!(s["state"][k], n);
        }
        support::assert_frame(s, &buf);
    }
}
#[test]
fn page_bindings_and_modal_builders() {
    let mut p = Page::<u8, &str>::new("Logs");
    p.bind_key(" ", "Pause", "pause")
        .add_footer_item("space", "Resume")
        .set_border_color(Color::Red)
        .set_border_style(Border::Double);
    p.set_content(|grid, model, nav, foot| {
        assert_eq!((*model, nav, foot), (3, 1, 2));
        grid.push(tuiframework::layout::Row::new());
    });
    assert!(p.has_key("space"));
    assert_eq!(p.bindings["space"].message, "pause");
    assert_eq!(p.footer["space"], "Resume");
    p.unbind_key("space");
    assert!(!p.has_key(" "));
    let mut fb = tuiframework::layout::FlexBox::new();
    p.content.unwrap()(&mut fb, &3, 1, 2);
    assert_eq!(fb.tracks.len(), 1);
    let count = Rc::new(Counter::new(0));
    let mut m = Overlay::<()>::modal();
    let calls = count.clone();
    m.set_content_func(move |_| calls.set(calls.get() + 1));
    let mut buf = Buffer::empty(Rect::new(0, 0, 30, 9));
    for _ in 0..2 {
        m.render(buf.area, &mut buf, Color::Reset);
    }
    assert_eq!(count.get(), 3);
    m.set_border_color(Color::Cyan)
        .apply_theme(theme_by_name("Nord").unwrap());
    assert!(m.follows_theme());
    assert_eq!(m.style().border_style.fg, Some(Color::Cyan));
    m.set_style(FrameStyle::default());
    assert!(!m.follows_theme());
}
#[test]
fn positioning_sizing_and_fake_clock_stack() {
    assert_eq!(calculate_position("?", 20, 10, 80, 24), (30, 7));
    assert_eq!(calculate_position("?B", 20, 10, 80, 24), (0, 14));
    let mut base = Overlay::<i32>::new();
    assert_eq!(base.validate(), Err(OverlayError::NoExitKey));
    base.set_size(50);
    assert_eq!(base.calculate_dimensions(100, 40), (50, 20));
    base.set_width(30).set_height_pct(25);
    assert_eq!(base.calculate_dimensions(100, 40), (30, 10));
    base.set_size(150);
    assert_eq!(base.calculate_dimensions(100, 40), (30, 40));
    base.set_width(500);
    assert_eq!(base.calculate_dimensions(100, 40), (100, 40));
    let mut stack = OverlayStack::new();
    let mut clock = ManualClock::default();
    base.set_exit_key("ctrl+c");
    assert!(matches!(
        stack.show(base.clone(), clock.elapsed()),
        Err(OverlayError::KeyConflict { exit: true, .. })
    ));
    base.set_exit_key("x").register_key("ctrl+q", 0);
    assert!(matches!(
        stack.show(base.clone(), clock.elapsed()),
        Err(OverlayError::KeyConflict { exit: false, .. })
    ));
    base.keys.clear();
    base.register_key(" ", 4);
    let first = stack.show(base, clock.elapsed()).unwrap();
    let cfg = NotificationSettings::default();
    let second = stack
        .show(
            Overlay::notification("hi", Level::Tip, &cfg),
            clock.elapsed(),
        )
        .unwrap();
    assert_eq!(stack.ids().collect::<Vec<_>>(), [first, second]);
    assert_eq!(stack.handle_key("space"), KeyResult::Message(4));
    assert_eq!(stack.handle_key("j"), KeyResult::Captured);
    clock.advance(Duration::from_secs(3) - Duration::from_nanos(1));
    stack.expire(clock.elapsed());
    assert_eq!(stack.len(), 2);
    clock.advance(Duration::from_nanos(1));
    stack.expire(clock.elapsed());
    assert_eq!(stack.len(), 1);
    assert_eq!(stack.handle_key("x"), KeyResult::Dismissed(first));
    assert_eq!(stack.handle_key("j"), KeyResult::Pass);
    let mut permanent = Overlay::notification("fixed", Level::Info, &cfg);
    permanent.set_timeout(Duration::ZERO);
    let third = stack.show(permanent, clock.elapsed()).unwrap();
    clock.advance(Duration::MAX);
    stack.expire(clock.elapsed());
    assert_eq!(stack.ids().collect::<Vec<_>>(), [third]);
}
#[test]
fn all_levels_and_theme_updates() {
    let mut cfg = NotificationSettings::default();
    let custom = cfg.levels[7].clone();
    assert_eq!(cfg.level_style(-1), &cfg.levels[0]);
    cfg.set_level_style(99, custom.clone());
    assert_ne!(cfg.levels[0], custom);
    cfg.set_level_style(0, custom.clone());
    assert_eq!(cfg.level_style(0), &custom);
    cfg.apply_theme(theme_by_name("Retro").unwrap());
    cfg.width = 0;
    cfg.width_pct = 30;
    for level in Level::ALL {
        let mut n = Overlay::<()>::notification("ok", level, &cfg);
        assert_eq!(n.level(), Some(level));
        assert_eq!(n.message(), Some("ok"));
        assert!(!n.blocking);
        assert_eq!(n.exit_key, "esc");
        assert_eq!(
            n.style().border_style.fg,
            Some(cfg.levels[level as usize].border)
        );
        n.set_content("saved");
        assert!(n.content().ends_with("saved"));
        n.set_level(Level::Error);
        assert!(n.content().starts_with(&cfg.levels[7].icon));
        assert_eq!(n.calculate_dimensions(100, 30), (30, 3));
    }
}
#[test]
fn canvas_styles_links_cluster_boundaries_and_replacement() {
    let s="\x1b]8;id=x;https://example.test\x07\x1b[1;2;3;4:3;38:2::1:2:3;48;5;7;58;5;9me\u{301}界\x1b[0mQ\x1b]8;;\x1b\\";
    let cells = parse_cells(s, 5);
    assert_eq!(cells[0].symbol, "e\u{301}");
    assert_eq!(cells[1].width, 2);
    assert_eq!(cells[2].width, 0);
    assert_eq!(cells[0].paint.underline, 3);
    assert_eq!(cells[0].paint.foreground, rgb24(0x010203));
    assert_eq!(cells[0].paint.underline_color, Color::Indexed(9));
    assert!(cells[0]
        .paint
        .attributes
        .contains(Modifier::BOLD | Modifier::DIM | Modifier::ITALIC));
    assert_eq!(cells[3].paint.hyperlink, "id=x;https://example.test");
    assert_eq!(parse_cells(&render_cells(&cells), 5), cells);
    let mut canvas = Canvas::new();
    canvas
        .reset(6, 1, Color::Black)
        .draw(&["界界界"], 0, 0, 6, 1, Color::Red)
        .draw(&["x"], 1, 0, 2, 1, Color::Blue);
    let row = parse_cells(&canvas.to_string(), 6);
    assert_eq!(
        row.iter().map(|c| c.symbol.as_str()).collect::<Vec<_>>(),
        [" ", "x", " ", " ", "界", ""]
    );
    assert_eq!(row[0].paint.background, Color::Red);
    assert_eq!(row[2].paint.background, Color::Blue);
    canvas.reset(2, 1, Color::Reset);
    assert_eq!(canvas.to_string(), "  ");
}

#[test]
fn blended_border_matches_go_and_solid_override() {
    let case = presentation_cases()
        .into_iter()
        .find(|c| c["case"] == "presentation/gradient")
        .unwrap();
    let area = Rect::new(0, 0, 8, 3);
    let mut buffer = Buffer::empty(area);
    let mut popup = Overlay::<()>::new();
    popup
        .set_content("hi")
        .set_width(8)
        .set_height(3)
        .set_padding(0, 0)
        .set_border_blend(&[rgb24(0xff0000), rgb24(0x00ff00), rgb24(0x0000ff)]);
    popup.render(area, &mut buffer, Color::Reset);
    support::assert_frame(&case, &buffer);
    popup.set_border_foreground(Color::Blue);
    popup.render(area, &mut buffer, Color::Reset);
    for x in 0..8 {
        assert_eq!(buffer[(x, 0)].fg, Color::Blue);
    }
}
#[test]
fn malformed_ansi_escapes_and_color_parameters() {
    assert_eq!(
        parse_cells("\x1b[38;2;;1;2mx", 1)[0].paint,
        Paint::default()
    );
    assert_eq!(
        parse_cells("\x1b[1;38;5;0mx", 1)[0].paint.attributes,
        Modifier::BOLD
    );
    for input in [
        "a\x1b[2Kb\x1b[10;5Hc",
        "ab\x1b7c",
        "abc\x1b[31",
        "abc\x1b]0;title",
    ] {
        assert_eq!(render_cells(&parse_cells(input, 3)), "abc");
    }
    for (n, kind) in [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 0)] {
        assert_eq!(
            parse_cells(&format!("\x1b[4:{n}mx"), 1)[0].paint.underline,
            kind
        );
    }
}

#[test]
fn stable_z_order_focus_restoration_and_repeated_renders() {
    let mut stack = OverlayStack::<&str>::new();
    let mut ids = Vec::new();
    for (z, exit) in [(5, "a"), (1, "b"), (5, "c"), (3, "d")] {
        let mut o = Overlay::new();
        o.set_z_index(z).set_exit_key(exit).register_key("k", exit);
        ids.push(stack.show(o, Duration::ZERO).unwrap());
    }
    assert_eq!(
        stack.ids().collect::<Vec<_>>(),
        [ids[1], ids[3], ids[0], ids[2]]
    );
    assert_eq!(stack.handle_key("k"), KeyResult::Message("c"));
    stack.bring_to_front(ids[1]);
    assert_eq!(stack.top().unwrap().z_index, 6);
    assert_eq!(stack.handle_key("k"), KeyResult::Message("b"));
    assert_eq!(stack.hide(), Some(ids[1]));
    assert_eq!(stack.handle_key("k"), KeyResult::Message("c"));
    assert!(stack.hide_by_id(ids[2]));
    assert!(!stack.hide_by_id(ids[2]));
    stack.clear();
    assert!(stack.is_empty());
    let mut o = Overlay::<()>::modal();
    o.set_content("one")
        .set_exit_key("esc")
        .set_width(14)
        .set_height(5);
    let area = Rect::new(0, 0, 24, 9);
    let mut first = Buffer::empty(area);
    o.render(area, &mut first, Color::Black);
    let mut replay = Buffer::empty(area);
    o.render(area, &mut replay, Color::Black);
    assert_eq!(first, replay);
    o.set_content("two");
    o.render(area, &mut replay, Color::Black);
    assert_ne!(first, replay);
    o.apply_theme(theme_by_name("Nord").unwrap());
    let mut after = Buffer::empty(area);
    o.render(area, &mut after, Color::Black);
    assert_ne!(replay, after);
}
#[test]
fn process_defaults_reach_new_and_restyled_notifications() {
    let mut config = notification_config().write().unwrap();
    let saved = config.clone();
    config.position = Position::TopCenter;
    config.timeout = Duration::from_secs(5);
    drop(config);
    let mut notice = tip::<()>("help");
    assert_eq!(notice.position, Position::TopCenter);
    assert_eq!(notice.timeout, Duration::from_secs(5));
    let mut config = notification_config().write().unwrap();
    config.levels[0].icon = ">".into();
    drop(config);
    notice.set_level(Level::Info);
    assert_eq!(notice.content(), "> help");
    *notification_config().write().unwrap() = saved;
}

#[test]
fn named_theme_and_palette_registries() {
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("../conformance/fixtures/palettes.json")).unwrap();
    assert_eq!(all_palettes().len(), expected.len());
    assert_eq!(all_themes().len(), expected.len());
    let mut names = std::collections::BTreeSet::new();
    let pairs = [
        ("DraculaLight", "Dracula"),
        ("CatLatte", "CatMocha"),
        ("TokyoDay", "TokyoNight"),
        ("RosePineDawn", "RosePine"),
        ("GruvboxLight", "Gruvbox"),
    ];
    for ((want, palette), theme) in expected.iter().zip(all_palettes()).zip(all_themes()) {
        let name = want["Name"].as_str().unwrap();
        assert!(names.insert(name));
        assert_eq!(palette.name, name);
        assert_eq!(theme.name(), name);
        assert_eq!(theme.name(), theme.palette.name);
        assert!(std::ptr::eq(theme, theme_by_name(name).unwrap()));
        assert!(std::ptr::eq(palette, palette_by_name(name).unwrap()));
        assert_ne!(theme.palette.primary, Color::Reset);
        assert_eq!(
            theme.is_dark(),
            !pairs.iter().any(|(light, _)| *light == name)
        );
        let paired = pairs.iter().find_map(|(light, dark)| {
            if *light == name {
                Some(*dark)
            } else if *dark == name {
                Some(*light)
            } else {
                None
            }
        });
        assert_eq!(counterpart(theme).map(Theme::name), paired);
    }
    for name in ["", "unknown", "nord"] {
        assert!(theme_by_name(name).is_none() && palette_by_name(name).is_none());
    }
}

#[test]
fn custom_theme_resolves_hero_and_glow_without_mutating_its_source() {
    let original = palette_by_name("Dracula").unwrap();
    let mut palette = original.clone();
    palette.name = "Mine".into();
    palette.primary = Color::Reset;
    palette.hero = Color::Blue;
    palette.key_press_highlight = Color::Reset;
    let theme = Theme::new(palette.clone());
    assert_eq!(theme.name(), "Mine");
    assert_eq!(theme.palette.primary, Color::Blue);
    assert_eq!(palette.primary, Color::Reset);
    assert_eq!(theme.key_glow_color(), palette.green_lt);
    assert_eq!(theme.footer_glow.fg, Some(theme.key_glow_color()));
    palette.key_press_highlight = rgb24(0xe00005);
    let other = Theme::new(palette);
    assert_eq!(other.key_glow_color(), rgb24(0xe00005));
    assert_eq!(other.footer_glow.fg, Some(other.key_glow_color()));
    assert_eq!(original.name, "Dracula");
    assert!(counterpart(&other).is_none());
}
