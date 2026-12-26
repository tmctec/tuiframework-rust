// TESTMASTER: id=albireo-overlay-parity tier=? parallel=yes
use std::{cell::Cell as Counter, rc::Rc, time::Duration};
use tuiframework::{
    layout::{Cell as GridCell, FlexBox, Row},
    overlays::*,
    ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::{Color, Modifier, Style},
        widgets::Padding,
    },
    styles::{theme_by_name, Border, FrameStyle, NotificationStyle, Theme},
};

fn draw<M>(o: &Overlay<M>, w: u16, h: u16) -> (Rect, Buffer) {
    let area = Rect::new(0, 0, w, h);
    let mut b = Buffer::empty(area);
    let r = o.render(area, &mut b, Color::Reset);
    (r, b)
}
fn row(b: &Buffer, y: u16) -> String {
    (b.area.x..b.area.right())
        .map(|x| b[(x, y)].symbol())
        .collect()
}
fn add_cell(g: &mut FlexBox, text: &str) {
    g.push(Row::new().cell(GridCell::new(1, 1).text(text.to_owned())));
}

#[test]
fn overlay_defaults_bindings_visibility_and_styles() {
    let mut o = Overlay::<i32>::new();
    assert!(o.blocking && !o.visible && o.keys.is_empty() && o.flexbox().is_none());
    assert_eq!((o.position, o.size(), o.z_index), (Position::Center, 80, 0));
    assert_eq!(o.title(), "");
    assert_eq!(o.content(), "");
    assert_eq!(o.exit_key, "");
    assert_eq!(o.validate(), Err(OverlayError::NoExitKey));
    assert_eq!(o.style().border, Border::Rounded);
    assert_eq!(o.style().padding, Padding::new(2, 2, 1, 1));
    let original = std::ptr::from_ref(&o);
    assert_eq!(
        original,
        std::ptr::from_mut(
            o.set_content("ok")
                .set_title("T")
                .set_exit_key(" ")
                .set_position(Position::BottomLeft)
                .set_blocking(false)
                .set_z_index(6)
        )
        .cast_const()
    );
    assert_eq!(o.content(), "ok");
    assert_eq!(o.title(), "T");
    assert_eq!(o.exit_key, "space");
    assert!(!o.has_key("space"));
    assert!(o.validate().is_ok());
    assert_eq!(
        (o.position, o.blocking, o.z_index),
        (Position::BottomLeft, false, 6)
    );
    o.show();
    assert!(o.visible);
    o.hide();
    assert!(!o.visible);
    o.register_key("y", 5)
        .register_key("y", 6)
        .register_keys([("n".to_string(), 1), (" ".to_string(), 2)]);
    assert_eq!(o.keys.len(), 3);
    assert_eq!(o.keys["space"], 2);
    assert_eq!(o.keys["y"], 6);
    assert!(o.has_key("n"));
    let style = FrameStyle {
        border: Border::Hidden,
        ..Default::default()
    };
    o.set_style(style.clone());
    assert_eq!(o.style(), &style);
    let changed = o
        .set_border(Border::Thick)
        .set_padding(1, 3)
        .set_border_foreground(Color::Green)
        .set_border_background(Color::Red)
        .set_background(Color::Black)
        .set_foreground(Color::White);
    assert_eq!(std::ptr::from_ref(changed), original);
    assert_eq!(o.style().border, Border::Thick);
    assert_eq!(
        o.style().border_style,
        Style::new().fg(Color::Green).bg(Color::Red)
    );
    assert_eq!(
        o.style().text,
        Style::new().fg(Color::White).bg(Color::Black)
    );
    assert_eq!(o.style().padding, Padding::new(3, 3, 1, 1));
    o.set_border_blend(&[Color::Red, Color::Blue]);
    assert_eq!(o.style().border_blend, [Color::Red, Color::Blue]);
    o.set_border_foreground(Color::Yellow);
    assert!(o.style().border_blend.is_empty());
    o.set_border_blend(&[Color::Blue]);
    assert!(o.style().border_blend.is_empty());
}
#[test]
fn sizing_clamps_and_orders_independent_axes() {
    let mut o = Overlay::<()>::new();
    let check = |o: &Overlay<()>, width, height| {
        assert_eq!(o.calculate_dimensions(100, 50), (width, height));
        for (w, h) in [(1, 1), (80, 24), (0, 0), (200, 3)] {
            let d = o.calculate_dimensions(w, h);
            assert!(d.0 <= w && d.1 <= h);
        }
    };
    assert_eq!((o.effective_width(), o.effective_height()), (80, 80));
    check(&o, 80, 40);
    check(o.set_size(150), 100, 50);
    o.set_size(-8);
    assert_eq!(o.size(), 1);
    o.set_width(42)
        .set_height(7)
        .set_width_pct(-7)
        .set_height_pct(115);
    assert_eq!(
        (
            o.width_fixed(),
            o.height_fixed(),
            o.width_pct(),
            o.height_pct()
        ),
        (0, 0, 1, 100)
    );
    check(o.set_width_pct(33).set_height_pct(33), 33, 16);
    assert_eq!((o.effective_width(), o.effective_height()), (33, 33));
    check(o.set_width(30).set_height_pct(20), 30, 10);
    check(o.set_width_pct(50).set_height(7), 50, 7);
    check(o.set_width(30).set_size(50), 30, 7);
    assert_eq!((o.width_pct(), o.height_pct()), (0, 0));
    assert_eq!((o.effective_width(), o.effective_height()), (50, 50));
    check(o.set_width(0).set_height(-7), 1, 1);
    check(o.set_width(500).set_height(500), 100, 50);
}

#[test]
fn modal_theme_following_and_content_callbacks() {
    let mut m = Overlay::<i32>::modal();
    let base = std::ptr::from_ref(&m);
    assert!(m.blocking && m.follows_theme());
    assert_eq!((m.size(), m.position), (80, Position::Center));
    assert_eq!(m.z_index, 0);
    assert_eq!(m.validate(), Err(OverlayError::NoExitKey));
    let calls = Rc::new(Counter::new(0));
    let counts = calls.clone();
    let modal = m
        .set_title("Title")
        .set_content_func(move |grid| {
            counts.set(counts.get() + 1);
            add_cell(grid, "body");
        })
        .set_size(50)
        .set_position(Position::TopLeft)
        .set_exit_key("esc")
        .set_blocking(false)
        .register_key("y", 1)
        .register_keys([("n".into(), 2)])
        .set_z_index(4);
    assert_eq!(std::ptr::from_ref(modal), base);
    assert_eq!(calls.get(), 1);
    assert_eq!(
        (m.size(), m.position, m.blocking, m.z_index),
        (50, Position::TopLeft, false, 4)
    );
    assert_eq!((&m.keys["y"], &m.keys["n"]), (&1, &2));
    assert_eq!(m.exit_key, "esc");
    assert!(m.validate().is_ok());
    for name in ["Dracula", "Gruvbox", "Retro", "Nord"] {
        let t = theme_by_name(name).unwrap();
        if name != "Dracula" {
            m.apply_theme(t);
        }
        assert_eq!(
            m.style().text,
            Style::new().fg(t.palette.fg1).bg(t.modal_background)
        );
        assert_eq!(
            m.style().border_style,
            Style::new().fg(t.modal_border_color).bg(t.modal_background)
        );
        assert_eq!(m.style().border, t.modal_border);
        assert_eq!(m.style().padding, Padding::new(2, 2, 1, 1));
        let (area, b) = draw(&m, 64, 24);
        assert_eq!(area, Rect::new(0, 0, 32, 12));
        assert!(row(&b, 2).contains("Title"));
        assert_eq!(b[(3, 2)].fg, t.modal_title.fg.unwrap());
        assert!(b[(3, 2)].modifier.contains(Modifier::BOLD));
        assert!(row(&b, 4).contains("body"));
        assert_eq!(m.flexbox().as_ref().unwrap().area, Rect::new(0, 0, 26, 6));
    }
    assert_eq!(calls.get(), 5);
    let nord = theme_by_name("Nord").unwrap();
    let mut palette = nord.palette.clone();
    palette.border_blend = [Color::Red, Color::Blue];
    let t = Theme::new(palette);
    m.apply_theme(&t);
    assert_eq!(m.style().border_blend, [Color::Red, Color::Blue]);
    m.apply_theme(nord);
    assert!(m.style().border_blend.is_empty());
    m.set_border_color(Color::Green).apply_theme(&t);
    assert_eq!(m.style().border_style.fg, Some(Color::Green));
    assert!(m.style().border_blend.is_empty());
    let custom = FrameStyle {
        border: Border::Thick,
        text: Style::new().bg(Color::Red),
        ..Default::default()
    };
    m.set_style(custom.clone());
    assert!(!m.follows_theme());
    assert_eq!(m.style(), &custom);
}

#[test]
fn content_precedence_geometry_title_and_rendered_footprint() {
    let mut o = Overlay::<()>::new();
    o.set_content("plain")
        .set_exit_key("esc")
        .set_position(Position::TopLeft);
    let (r, b) = draw(&o, 80, 24);
    assert_eq!((r.width, r.height), o.calculate_dimensions(80, 24));
    assert!(row(&b, 2).contains("plain"));
    let mut grid = FlexBox::new();
    add_cell(&mut grid, "static");
    o.set_flexbox(grid).set_width(40).set_height(10);
    let (r, b) = draw(&o, 80, 24);
    assert_eq!(r, Rect::new(0, 0, 40, 10));
    assert!(row(&b, 2).contains("static"));
    assert!(!row(&b, 2).contains("plain"));
    assert_eq!(o.content(), "plain");
    assert_eq!(o.flexbox().as_ref().unwrap().area, Rect::new(0, 0, 34, 6));
    o.set_content_func(|g| add_cell(g, "dynamic"));
    o.set_title("Head")
        .set_title_style(Style::new().fg(Color::Red).add_modifier(Modifier::ITALIC));
    let (_, b) = draw(&o, 80, 24);
    assert!(row(&b, 2).contains("Head"));
    assert_eq!(b[(3, 2)].fg, Color::Red);
    assert_eq!(b[(3, 2)].modifier, Modifier::ITALIC);
    assert!(row(&b, 4).contains("dynamic"));
    assert!(!row(&b, 4).contains("static"));
    assert_eq!(o.flexbox().as_ref().unwrap().area, Rect::new(0, 0, 34, 4));
    o.set_title("");
    let (untitled, b) = draw(&o, 80, 24);
    assert_eq!(untitled.height, r.height);
    assert!(row(&b, 2).contains("dynamic"));
    o.set_width(500).set_height(500);
    let (r, _) = draw(&o, 20, 10);
    assert_eq!(r, Rect::new(0, 0, 20, 10));
    let n = info::<()>("Saved");
    let (r, b) = draw(&n, 120, 40);
    assert_eq!(r, Rect::new(70, 0, 50, 3));
    assert!(row(&b, 1).contains("Saved"));
}

#[test]
fn notification_settings_defaults_and_level_fallbacks() {
    let cfg = notification_config().read().unwrap().clone();
    assert_eq!(
        (
            cfg.position,
            cfg.width,
            cfg.height,
            cfg.width_pct,
            cfg.height_pct
        ),
        (Position::TopRight, 50, 3, 0, 0)
    );
    assert_eq!(cfg.padding, Padding::horizontal(1));
    assert_eq!(cfg.border, Border::Rounded);
    assert!(!cfg.blocking);
    assert_eq!(cfg.timeout, Duration::from_secs(3));
    assert_eq!(cfg.exit_key, "esc");
    let mut cfg = NotificationSettings {
        position: Position::BottomLeft,
        width: 42,
        height: 5,
        width_pct: 60,
        height_pct: 15,
        padding: Padding::new(4, 4, 1, 1),
        border: Border::Thick,
        blocking: true,
        timeout: Duration::from_secs(7),
        ..cfg
    };
    cfg.set_exit_key(" ");
    assert_eq!(cfg.exit_key, "space");
    cfg.set_exit_key("q");
    let n = Overlay::<()>::notification("hi", Level::Info, &cfg);
    assert_eq!(n.style().border, Border::Thick);
    assert_eq!(n.style().padding, Padding::new(4, 4, 1, 1));
    assert_eq!(
        (
            n.position,
            n.width_fixed(),
            n.height_fixed(),
            n.width_pct(),
            n.height_pct(),
            n.blocking
        ),
        (Position::BottomLeft, 42, 5, 0, 0, true)
    );
    assert_eq!(n.timeout, Duration::from_secs(7));
    assert_eq!(n.exit_key, "q");
    for name in ["Retro", "Dracula"] {
        let t = theme_by_name(name).unwrap();
        cfg.apply_theme(t);
        let styles = [
            &t.notif_info,
            &t.notif_note,
            &t.notif_tip,
            &t.notif_important,
            &t.notif_success,
            &t.notif_warning,
            &t.notif_caution,
            &t.notif_error,
        ];
        for (i, style) in styles.into_iter().enumerate() {
            assert_eq!(cfg.level_style(i as isize), style);
        }
        assert_eq!(cfg.border, t.notif_border);
        assert_eq!(
            (cfg.width, cfg.height, cfg.width_pct, cfg.height_pct),
            (42, 5, 60, 15)
        );
        assert_eq!(cfg.position, Position::BottomLeft);
        assert_eq!(cfg.timeout, Duration::from_secs(7));
        assert_eq!(cfg.exit_key, "q");
    }
    let custom = NotificationStyle {
        icon: String::new(),
        foreground: Color::White,
        background: Color::Black,
        border: Color::Red,
    };
    let initial = cfg.levels.clone();
    for index in [-1, 8, 100] {
        assert_eq!(cfg.level_style(index), &initial[0]);
        cfg.set_level_style(index, custom.clone());
        assert_eq!(cfg.levels, initial);
        assert_eq!(Level::from_index(index).to_string(), "Info");
    }
    cfg.set_level_style(2, custom.clone());
    assert_eq!(cfg.levels[2], custom);
    assert_eq!(cfg.levels[1], initial[1]);
    cfg.width = 0;
    cfg.height = 0;
    let n = Overlay::<()>::notification("plain", Level::Tip, &cfg);
    assert_eq!(n.content(), "plain");
    assert_eq!(n.calculate_dimensions(100, 50), (60, 7));
    assert_eq!((n.width_fixed(), n.height_fixed()), (0, 0));
    cfg.width_pct = 0;
    cfg.height_pct = 0;
    let n = Overlay::<()>::notification("plain", Level::Tip, &cfg);
    assert_eq!(n.calculate_dimensions(100, 50), (80, 40));
}
#[test]
fn notification_factories_and_overrides() {
    let cfg = NotificationSettings::default();
    let all = [
        info::<()>("msg"),
        note("msg"),
        tip("msg"),
        important("msg"),
        success("msg"),
        warning("msg"),
        caution("msg"),
        error("msg"),
    ];
    let names = [
        "Info",
        "Note",
        "Tip",
        "Important",
        "Success",
        "Warning",
        "Caution",
        "Error",
    ];
    for (i, mut n) in all.into_iter().enumerate() {
        let level = Level::ALL[i];
        let style = &cfg.levels[i];
        assert_eq!(n.level(), Some(level));
        assert_eq!(level.to_string(), names[i]);
        assert_eq!(n.message(), Some("msg"));
        assert_eq!(n.content(), format!("{} msg", style.icon));
        assert_eq!(
            n.style().text,
            Style::new().fg(style.foreground).bg(style.background)
        );
        assert_eq!(
            n.style().border_style,
            Style::new().fg(style.border).bg(style.background)
        );
        assert_eq!(n.style().border, cfg.border);
        assert_eq!(n.style().padding, cfg.padding);
        let address = std::ptr::from_ref(&n);
        assert_eq!(
            std::ptr::from_mut(n.set_content("saved")).cast_const(),
            address
        );
        assert_eq!(n.message(), Some("saved"));
        assert_eq!(n.content(), format!("{} saved", style.icon));
        n.set_level(Level::Error);
        assert_eq!(n.content(), format!("{} saved", cfg.levels[7].icon));
        let custom = FrameStyle {
            text: Style::new().bg(Color::Green),
            ..Default::default()
        };
        n.set_style(custom.clone());
        assert_eq!(n.style(), &custom);
        n.set_level(Level::Error);
        assert_eq!(n.style().text.bg, Some(cfg.levels[7].background));
    }
    let mut n = warning::<i16>("Disk at 90%");
    n.set_width_pct(30).set_height_pct(20);
    assert_eq!(
        (
            n.width_pct(),
            n.height_pct(),
            n.width_fixed(),
            n.height_fixed()
        ),
        (30, 20, 0, 0)
    );
    n.set_width(12).set_height(2);
    assert_eq!(
        (
            n.width_pct(),
            n.height_pct(),
            n.width_fixed(),
            n.height_fixed()
        ),
        (0, 0, 12, 2)
    );
    n.set_size(25)
        .set_timeout(Duration::ZERO)
        .set_exit_key(" ")
        .set_blocking(true)
        .set_position(Position::BottomRight)
        .register_key("y", 44)
        .set_z_index(3);
    assert_eq!(
        (n.size(), n.timeout, n.blocking, n.position, n.z_index),
        (25, Duration::ZERO, true, Position::BottomRight, 3)
    );
    assert_eq!(n.keys["y"], 44);
    assert_eq!(n.exit_key, "space");
    n.set_border(Border::Double)
        .set_border_color(Color::Red)
        .set_border_background(Color::Green)
        .set_padding(1, 2)
        .set_background(Color::Blue)
        .set_foreground(Color::White);
    assert_eq!(
        n.style().text,
        Style::new().fg(Color::White).bg(Color::Blue)
    );
    assert_eq!(
        n.style().border_style,
        Style::new().fg(Color::Red).bg(Color::Green)
    );
    assert_eq!(n.style().border, Border::Double);
    assert_eq!(n.style().padding, Padding::new(2, 2, 1, 1));
}

#[test]
fn text_cache_invalidation_for_each_visual_setter() {
    let base = || {
        let mut o = Overlay::new();
        o.set_title("Title").set_content("body").set_exit_key("esc");
        o
    };
    type Change = fn(&mut Overlay<()>);
    let changes: [(&str, Change); 16] = [
        ("text", |o| {
            o.set_content("new body");
        }),
        ("size", |o| {
            o.set_size(40);
        }),
        ("width pct", |o| {
            o.set_width_pct(30);
        }),
        ("height pct", |o| {
            o.set_height_pct(30);
        }),
        ("width", |o| {
            o.set_width(24);
        }),
        ("height", |o| {
            o.set_height(7);
        }),
        ("frame", |o| {
            o.set_style(FrameStyle {
                border: Border::Double,
                ..Default::default()
            });
        }),
        ("border", |o| {
            o.set_border(Border::Thick);
        }),
        ("border fg", |o| {
            o.set_border_foreground(Color::Red);
        }),
        ("border gradient", |o| {
            o.set_border_blend(&[Color::Red, Color::Blue]);
        }),
        ("border bg", |o| {
            o.set_border_background(Color::Blue);
        }),
        ("padding", |o| {
            o.set_padding(0, 5);
        }),
        ("background", |o| {
            o.set_background(Color::Blue);
        }),
        ("foreground", |o| {
            o.set_foreground(Color::Red);
        }),
        ("title", |o| {
            o.set_title("Other");
        }),
        ("title style", |o| {
            o.set_title_style(Style::new().fg(Color::Red));
        }),
    ];
    for (name, set) in changes {
        let mut o = base();
        let initial = draw(&o, 80, 24);
        assert_eq!(initial, draw(&o, 80, 24));
        set(&mut o);
        let mut fresh = base();
        set(&mut fresh);
        let want = draw(&fresh, 80, 24);
        assert_ne!(want, initial, "setter {name}");
        assert_eq!(draw(&o, 80, 24), want, "setter {name}");
        assert_ne!(draw(&o, 120, 40).0, want.0);
    }
}

#[test]
fn ansi_colors_attributes_links_and_sgr_transitions() {
    let attrs = Modifier::BOLD
        | Modifier::DIM
        | Modifier::ITALIC
        | Modifier::SLOW_BLINK
        | Modifier::REVERSED
        | Modifier::HIDDEN
        | Modifier::CROSSED_OUT;
    let cells=parse_cells("\x1b[1;2;3;5;6;7;8;9;38;2;49;22;0;48;5;39;58;5;9;4:3ma\x1b[22;23;25;27;28;29;39;49;59;24mb",2);
    let a = &cells[0].paint;
    assert_eq!(a.attributes, attrs);
    assert_eq!(a.foreground, Color::Rgb(49, 22, 0));
    assert_eq!(a.background, Color::Indexed(39));
    assert_eq!(a.underline, 3);
    assert_eq!(a.underline_color, Color::Indexed(9));
    assert!(cells[0].has_background());
    assert!(!cells[1].has_background());
    assert_eq!(cells[1].paint, Paint::default());
    for (codes, color) in [
        ("30", Color::Black),
        ("31", Color::Red),
        ("90", Color::DarkGray),
        ("97", Color::White),
        ("38;5;99", Color::Indexed(99)),
        ("38:2::1:2:3", Color::Rgb(1, 2, 3)),
    ] {
        let c = parse_cells(&format!("\x1b[{codes}ma\x1b[39mb"), 2);
        assert_eq!(c[0].paint.foreground, color);
        assert_eq!(c[1].paint, Paint::default());
        assert_eq!(parse_cells(&render_cells(&c), 2), c);
    }
    for (s, u) in [
        ("4", 1),
        ("21", 2),
        ("4:2", 2),
        ("4:3", 3),
        ("4:4", 4),
        ("4:5", 5),
        ("4;4:0", 0),
        ("4:9", 0),
    ] {
        assert_eq!(parse_cells(&format!("\x1b[{s}mx"), 1)[0].paint.underline, u);
    }
    let styled =
        "\x1b]8;id=abc;https://example.test\x07\x1b[4:3;58:2::4:5:6mx\x1b[0my\x1b]8;;\x1b\\z";
    let links = parse_cells(styled, 3);
    assert_eq!(links[0].paint.underline_color, Color::Rgb(4, 5, 6));
    assert_eq!(links[1].paint.hyperlink, links[0].paint.hyperlink);
    assert_eq!(links[1].paint.underline, 0);
    assert_eq!(links[2].paint.hyperlink, "");
    assert_eq!(parse_cells(&render_cells(&links), 3), links);
    let plain = parse_cells("ab", 4);
    assert_eq!(render_cells(&plain), "ab  ");
    assert_eq!(parse_cells("abc", 0).len(), 0);
    assert_eq!(parse_cells("ab", 1)[0].symbol, "a");
    for bad in [
        "\x1b[48;2;1;2x\x1b[38;2;3;4xa",
        "\x1b[48;2;1;2m\x1b[38;9;3ma",
        "\x1b[38;2;;1;2ma",
    ] {
        assert_eq!(parse_cells(bad, 1), parse_cells("a", 1));
    }
    let plain_style = parse_cells("\x1b[1;31ma\x1b[3mb\x1b[22mc\x1b[0md", 4);
    let encoded = render_cells(&plain_style);
    assert_eq!(parse_cells(&encoded, 4), plain_style);
    assert!(encoded.contains("a\x1b[3mb"));
    assert!(encoded.contains("b\x1b[0m"));
    assert_eq!(
        parse_cells("\x1b[1;38;2;22;0;0ma", 1)[0].paint.attributes,
        Modifier::BOLD
    );
}
#[test]
fn unicode_clusters_and_display_width() {
    for (text, width) in [
        ("ที่", 1),
        ("🇯🇵", 2),
        ("⚠️", 2),
        ("👨‍👩‍👧", 2),
        ("1️⃣", 2),
        ("👍🏽", 2),
        ("日本語", 6),
        ("हिन्दी क्षि", 4),
        ("e\u{301}", 1),
    ] {
        let cells = parse_cells(text, width + 1);
        assert_eq!(cells.last().unwrap().symbol, " ", "{text}");
        assert_eq!(render_cells(&cells[..width]), text, "{text}");
    }
    let width = if matches!(
        std::env::var("RUNEWIDTH_EASTASIAN").as_deref(),
        Ok("1" | "true" | "TRUE" | "True" | "t" | "T")
    ) {
        4
    } else {
        2
    };
    let border = parse_cells("·─", width + 1);
    assert_eq!(render_cells(&border[..width]), "·─");
    let split = parse_cells("e\x1b[31m\u{301}x", 2);
    assert_eq!(split[0].symbol, "e\u{301}");
    assert_eq!(split[1].symbol, "x");
    assert_eq!(parse_cells("日", 1)[0].symbol, " ");
    for s in [
        "a\x1b[2Kb\x1b[10;5Hc",
        "ab\x1b7c",
        "abc\x1b",
        "abc\x1b[31",
        "abc\x1b]0;title",
    ] {
        assert_eq!(render_cells(&parse_cells(s, 3)), "abc");
    }
}
#[test]
fn canvas_clipping_filling_and_hyperlinks() {
    let mut c = Canvas::new();
    assert_eq!((c.width(), c.height()), (0, 0));
    c.reset(6, 2, Color::Black)
        .draw(&["\x1b[44mab\x1b[0mc"], 1, 0, 4, 1, Color::Red);
    let rows = c.to_string();
    let line = parse_cells(rows.lines().next().unwrap(), 6);
    assert_eq!(
        line.iter().map(|c| c.paint.background).collect::<Vec<_>>(),
        [
            Color::Black,
            Color::Blue,
            Color::Blue,
            Color::Red,
            Color::Red,
            Color::Black
        ]
    );
    assert_eq!((c.width(), c.height()), (6, 2));
    assert!(parse_cells(rows.lines().nth(1).unwrap(), 6)
        .iter()
        .all(|c| c.paint.background == Color::Black));
    let out = fill_background(&["abcdef", "\x1b[31;44ma\x1b[49mb"], 3, Color::Magenta);
    let first = parse_cells(&out[0], 3);
    assert_eq!(
        first.iter().map(|c| c.symbol.as_str()).collect::<String>(),
        "abc"
    );
    let second = parse_cells(&out[1], 3);
    assert_eq!(second[0].paint.background, Color::Blue);
    assert_eq!(second[1].paint.foreground, Color::Red);
    assert_eq!(second[1].paint.background, Color::Magenta);
    assert_eq!(second[2].symbol, " ");
    assert_eq!(second[2].paint.background, Color::Magenta);
    c.reset(4, 2, Color::Reset)
        .draw(&["123456", "abcdef"], -1, -2, 3, 2, Color::Reset)
        .draw(&["XY"], 3, 1, 6, 4, Color::Reset);
    c.draw(&["ignored"], 99, 0, 2, 1, Color::Reset);
    assert_eq!(c.to_string(), "123 \nabcX");
    c.reset(4, 3, Color::Reset)
        .draw(&["...."; 3], 0, 0, 4, 3, Color::Reset)
        .draw(&["xy"], 1, 0, 2, 2, Color::Reset);
    assert_eq!(c.to_string(), ".xy.\n.  .\n....");
    c.reset(1, 1, Color::Reset);
    assert_eq!(c.to_string(), " ");
    c.reset(0, 0, Color::Reset);
    assert_eq!(c.to_string(), "");
    for (x, text, result) in [
        (1, "x", " x本語"),
        (2, "x", "日x 語"),
        (1, "xx", " xx 語"),
        (2, "xx", "日xx語"),
        (5, "x", "日本 x"),
    ] {
        c.reset(6, 1, Color::Reset)
            .draw(&["日本語"], 0, 0, 6, 1, Color::Reset)
            .draw(&[text], x, 0, text.len() as u16, 1, Color::Reset);
        assert_eq!(c.to_string(), result);
    }
    c.reset(5, 1, Color::Reset)
        .draw(
            &["\x1b]8;id=one;https://example.test\x07\x1b[4:3;58;5;10;1mabcde"],
            0,
            0,
            5,
            1,
            Color::Reset,
        )
        .draw(&["zz"], 1, 0, 2, 1, Color::Reset);
    let cells = parse_cells(&c.to_string(), 5);
    for (index, cell) in cells.iter().enumerate() {
        if (1..=2).contains(&index) {
            assert_eq!(cell.paint, Paint::default());
        } else {
            assert_eq!(cell.paint.hyperlink, "id=one;https://example.test");
            assert_eq!(cell.paint.attributes, Modifier::BOLD);
            assert_eq!(cell.paint.underline, 3);
            assert_eq!(cell.paint.underline_color, Color::Indexed(10));
        }
    }
}

#[test]
fn malformed_terminal_bytes_consume_input() {
    for bytes in [&b"\xff"[..], b"\xc3", b"a\xff\xfeb", b"\x80\x80"] {
        let input = String::from_utf8_lossy(bytes);
        let cells = parse_cell_bytes(bytes, input.chars().count());
        assert_eq!(render_cells(&cells), input);
    }
}

struct CountingAllocator;
thread_local! { static ALLOCATIONS: Counter<Option<usize>> = const { Counter::new(None) }; }
#[global_allocator]
static TEST_ALLOCATOR: CountingAllocator = CountingAllocator;
unsafe impl std::alloc::GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        ALLOCATIONS.with(|c| c.set(c.get().map(|n| n + 1)));
        // The system allocator takes ownership of the allocation for this exact layout.
        unsafe { std::alloc::System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        // Each allocation from this allocator passes through the system allocator.
        unsafe { std::alloc::System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.with(|c| c.set(c.get().map(|n| n + 1)));
        // The allocation and layout belong to the same system allocator.
        unsafe { std::alloc::System.realloc(ptr, layout, new_size) }
    }
}
#[test]
fn canvas_reuses_storage_across_frames() {
    let text = "a".repeat(80);
    let mut c = Canvas::new();
    let mut paint = || {
        c.reset(80, 24, Color::Reset)
            .draw(&[&text], 0, 0, 80, 1, Color::Reset)
            .to_ansi()
    };
    let expected = paint();
    for _ in 0..20 {
        ALLOCATIONS.with(|n| n.set(Some(0)));
        let actual = paint();
        let count = ALLOCATIONS.with(|n| n.replace(None).unwrap());
        assert_eq!(actual, expected);
        assert!(count <= 2, "frame allocated {count} times");
    }
}

#[test]
fn public_overlay_examples() {
    assert_eq!(calculate_position("CC", 20, 10, 80, 24), (30, 7));
    assert_eq!(calculate_position("RB", 20, 10, 80, 24), (60, 14));
    let mut c = Canvas::new();
    c.reset(12, 3, Color::Reset)
        .draw(&["............"; 3], 0, 0, 12, 3, Color::Reset)
        .draw(&["+----+", "| hi |", "+----+"], 3, 0, 6, 3, Color::Reset);
    assert_eq!(c.to_ansi(), "...+----+...\n...| hi |...\n...+----+...");
    let mut o = Overlay::<()>::new();
    assert_eq!(
        o.validate().unwrap_err().to_string(),
        "overlay must have an exit key defined: call SetExitKey()"
    );
    assert!(o.set_exit_key("esc").validate().is_ok());
    o.set_size(50);
    assert_eq!(o.calculate_dimensions(100, 40), (50, 20));
    o.set_width(30).set_height_pct(25);
    assert_eq!(o.calculate_dimensions(100, 40), (30, 10));
    assert_eq!(
        Overlay::<()>::new()
            .set_width(500)
            .calculate_dimensions(100, 40),
        (100, 32)
    );
    let mut n = warning::<()>("Disk at 90%");
    n.set_timeout(Duration::ZERO)
        .set_position(Position::BottomRight);
    assert_eq!(n.level(), Some(Level::Warning));
    assert_eq!(n.message(), Some("Disk at 90%"));
    assert_eq!(
        (n.position, n.blocking, n.exit_key.as_str(), n.timeout),
        (Position::BottomRight, false, "esc", Duration::ZERO)
    );
    let cfg = NotificationSettings {
        position: Position::TopCenter,
        timeout: Duration::from_secs(5),
        ..Default::default()
    };
    let tip = Overlay::<()>::notification("Press ? for help", Level::Tip, &cfg);
    assert_eq!(
        (tip.position, tip.timeout),
        (Position::TopCenter, Duration::from_secs(5))
    );
}

#[test]
fn gradient_survives_canvas_composition() {
    let mut o = Overlay::<()>::new();
    o.set_content("hi")
        .set_width(8)
        .set_height(3)
        .set_position(Position::TopLeft)
        .set_padding(0, 0)
        .set_border_blend(&[Color::Red, Color::Blue]);
    let (_, layer) = draw(&o, 8, 3);
    let lines = (0..3)
        .map(|y| {
            let mut cells = parse_cells(&row(&layer, y), 8);
            for (x, c) in cells.iter_mut().enumerate() {
                let src = &layer[(x as u16, y)];
                c.paint.foreground = src.fg;
                c.paint.background = src.bg;
            }
            render_cells(&cells)
        })
        .collect::<Vec<_>>();
    let mut canvas = Canvas::new();
    canvas
        .reset(12, 5, Color::Reset)
        .draw(&["............"; 5], 0, 0, 12, 5, Color::Reset)
        .draw(&lines, 2, 1, 8, 3, Color::Reset);
    let mut frame = Buffer::empty(Rect::new(0, 0, 12, 5));
    canvas.render(frame.area, &mut frame);
    assert_eq!(frame[(0, 0)].symbol(), ".");
    assert_eq!(frame[(11, 4)].symbol(), ".");
    assert!(
        (0..8)
            .map(|x| frame[(x + 2, 1)].fg)
            .collect::<std::collections::HashSet<_>>()
            .len()
            >= 3
    );
    for y in 0..3 {
        for x in 0..8 {
            let actual = &frame[(x + 2, y + 1)];
            let expected = &layer[(x, y)];
            assert_eq!(
                (actual.symbol(), actual.fg, actual.bg),
                (expected.symbol(), expected.fg, expected.bg)
            );
        }
    }
}
