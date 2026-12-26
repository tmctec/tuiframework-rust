use super::*;
use tuiframework::{
    layout::{Alignment, VerticalAlignment},
    ratatui::style::Style,
    styles::hex,
};
pub(super) fn row(g: &mut FlexBox, text: impl Into<String>, height: u16, style: Style) {
    g.push(
        Row::new().fixed(height).cell(
            Cell::new(1, 1)
                .text(text.into())
                .style(style)
                .align(Alignment::Center, VerticalAlignment::Center),
        ),
    );
}
fn help(p: &mut AppPage<State, Action>, guidance: &str) {
    p.bind_key(
        "?",
        "Help",
        Msg::ShowModal {
            title: "Help".into(),
            content: guidance.into(),
            size: 55,
            z: 100,
        },
    );
}
const FAKE: [&str; 5] = ["Home", "Products", "Orders", "Reports", "Settings"];
fn theme_page(g: &mut FlexBox, m: &Model<State>) {
    let p = &m.theme.palette;
    row(
        g,
        format!(
            "Theme {} / {}: {}",
            m.custom.theme_index(&m.theme) + 1,
            m.custom.themes.len(),
            p.name
        ),
        1,
        m.theme.text_heading,
    );
    row(
        g,
        format!("Fg0 {}   Bg0 {}", hex(p.fg0), hex(p.bg0)),
        1,
        m.theme.muted_style,
    );
    for colors in [
        [p.red, p.orange, p.yellow, p.green, p.blue, p.purple, p.aqua],
        [
            p.red_lt,
            p.orange_lt,
            p.yellow_lt,
            p.green_lt,
            p.blue_lt,
            p.purple_lt,
            p.aqua_lt,
        ],
        [
            p.red_dk,
            p.orange_dk,
            p.yellow_dk,
            p.green_dk,
            p.blue_dk,
            p.purple_dk,
            p.aqua_dk,
        ],
        [p.bg0, p.bg1, p.bg2, p.bg3, p.fg0, p.fg1, p.fg2],
        [
            p.hero,
            p.hero_dk,
            p.primary,
            p.secondary,
            p.accent,
            p.success,
            p.warning,
        ],
    ] {
        let mut strip = Row::new().fixed(1);
        for c in colors {
            strip.push(
                Cell::new(1, 1)
                    .style(
                        Style::new()
                            .fg(if tuiframework::styles::is_dark(c) {
                                p.fg0
                            } else {
                                p.bg0
                            })
                            .bg(c),
                    )
                    .text(hex(c)),
            )
        }
        g.push(strip);
    }
    let mut preview = Row::new().fixed(1);
    for (i, label) in FAKE.iter().enumerate() {
        preview.push(
            Cell::new(1, 1)
                .style(if i == m.custom.fake {
                    m.theme.tab_active.text
                } else {
                    m.theme.tab_inactive.text
                })
                .text(*label),
        )
    }
    g.push(preview);
    row(g, "a moves the focus", 1, m.theme.muted_style)
}
pub(super) fn showcase() -> Section<State, Action> {
    let mut section = Section::new("Showcase");
    for (name, guidance) in [
        ("Welcome", help::WELCOME_HELP),
        ("Themes", help::THEMES_HELP),
        ("Custom Theme", help::CUSTOM_THEME_HELP),
        ("Overlays", help::OVERLAYS_HELP),
        ("Terminal", help::TERMINAL_HELP),
    ] {
        let mut page = Page::new(name);
        page.set_content(move|g,m:&Model<State>,_,_|{
            let theme=&m.theme;let state=&m.custom;
            match name{
                "Welcome"=>{row(g,"Welcome",1,theme.text_heading);row(g,format!("{} themes to try, a settings popup on s, help on ? for every page",state.themes.len()),1,theme.muted_style);row(g,help::WELCOME_TREE,5,theme.card_style.text);row(g,help::WELCOME_KEYS,6,theme.muted_style)}
                "Themes"=>theme_page(g,m),
                "Custom Theme"=>{let p=&state.themes.last().unwrap().palette;row(g,"Custom theme: Cyberpunk",1,theme.text_heading);
                    row(g,if m.theme.name()=="Cyberpunk"{"active, c returns to the first theme"}else{"c applies it"},1,theme.muted_style);
                    for set in [[("Primary",p.primary),("PrimaryDark",p.primary_dark),("Secondary",p.secondary),("Accent",p.accent)],[("Success",p.success),("Warning",p.warning),("Error",p.error),("Info",p.info)]]{
                        let mut strip=Row::new().fixed(1);for(label,c)in set{strip.push(Cell::new(1,1).text(label).style(Style::new().fg(p.bg0).bg(c)))}g.push(strip)}
                    row(g,"let palette = Palette { name: String::from(\"MyTheme\"),\n    border: Border::Double, purple: rgb24(0xff00ff),\n    ..Default::default() };\nlet theme = Theme::new(palette);",6,theme.card_style.text);
                }
                "Overlays"=>{row(g,"Overlays",1,theme.text_heading);row(g,help::OVERLAYS_KEYS,7,theme.content_style);
                    row(g,format!("{} overlays · open modals: {}",m.overlay_count,m.open_modals.keys().cloned().collect::<Vec<_>>().join(", ")),2,theme.muted_style)}
                _=>{row(g,"Terminal",1,theme.text_heading);for (label,value) in [("Background",if !m.background_known{"not reported, dark assumed"}else if m.dark_background{"dark"}else{"light"}.into()),("Color profile",if m.color_profile==ColorProfile::Unknown{"not reported".into()}else{format!("{:?}",m.color_profile)}),("Key chords",if m.key_disambiguation{"yes: shift+enter and ctrl+h are keys of their own"}else{"no: bind a fallback beside shift+enter or ctrl+h"}.into()),("Window",if m.focused{"focused"}else{"not focused"}.into()),("Name and version",state.terminal.clone().unwrap_or_else(||"not reported".into())),("Window title",m.title.clone()),("Terminal colors",if m.terminal_colors{"on"}else{"off"}.into()),("Follow terminal",if m.follows_background{"on"}else{"off"}.into()),("Progress bar",if m.progress==Progress::None{"idle".into()}else{format!("{}%",m.progress_value)})]{
                    g.push(Row::new().fixed(1).cell(Cell::new(1,1).fixed_width(20).text(label).style(theme.muted_style)).cell(Cell::new(1,1).text(value).style(theme.content_style)));
                }}
            }
        });
        let keys: &[(&str, &str, Action)] = match name {
            "Themes" => &[
                ("left", "", Action::Theme(-1)),
                ("right", "", Action::Theme(1)),
                ("a", "Tab focus", Action::Fake),
                ("n", "Notify", Action::Notify),
            ],
            "Custom Theme" => &[("c", "Cyberpunk", Action::Cyberpunk)],
            "Overlays" => &[
                ("a", "", Action::Modal('A')),
                ("b", "", Action::Modal('B')),
                ("c", "", Action::Modal('C')),
                ("z", "Stack", Action::Stack),
                ("f", "Front A", Action::Front('A')),
                ("x", "Clear", Action::Clear),
            ],
            "Terminal" => &[
                ("p", "Progress", Action::Progress),
                ("c", "Copy theme", Action::Copy),
            ],
            _ => &[],
        };
        for (k, l, a) in keys {
            page.bind_key(k, *l, Msg::Custom(*a));
        }
        if name == "Overlays" {
            for (k, l, z) in [
                ("i", Level::Info, 10),
                ("w", Level::Warning, 20),
                ("e", Level::Error, 30),
            ] {
                page.bind_key(
                    k,
                    "",
                    Msg::Notify(format!("{l} notification at z-index {z}"), l, z),
                );
            }
        }
        if name == "Welcome" {
            page.add_footer_item("Tab", "Navigate");
        }
        help(&mut page, guidance);
        section.pages.push(page);
    }
    section
}
fn product(path: Vec<&'static str>) -> AppPage<State, Action> {
    let name = *path.last().unwrap();
    let mut p = Page::new(name);
    help(&mut p, help::CATALOG_HELP);
    p.set_content(move |g, m: &Model<State>, _, _| {
        row(g, path.join("  ›  "), 1, m.theme.muted_style);
        row(
            g,
            format!(
                "{name}: level {} of {}",
                path.len(),
                if ["Deals", "Kitchen", "Garden"].contains(&name) {
                    4
                } else {
                    path.len()
                }
            ),
            1,
            m.theme.text_heading,
        );
        row(g, format!("Products in {name}"), 2, m.theme.content_style);
        for y in 0..3 {
            let mut strip = Row::new().fixed(1);
            for (x, price) in ["$29", "$49", "$79"].iter().enumerate() {
                strip.push(
                    Cell::new(1, 1)
                        .text(*price)
                        .align(Alignment::Center, VerticalAlignment::Center)
                        .style(if (x as i8, y) == m.custom.cursor {
                            m.theme.label_style.text
                        } else {
                            m.theme.muted_style
                        }),
                )
            }
            g.push(strip)
        }
        row(
            g,
            if m.navigating {
                "Tab navigation"
            } else {
                "Arrows move the cursor"
            },
            1,
            m.theme.muted_style,
        );
    });
    for (k, x, y) in [
        ("up", 0, -1),
        ("down", 0, 1),
        ("left", -1, 0),
        ("right", 1, 0),
    ] {
        p.bind_key(k, "", Msg::Custom(Action::Move(x, y)));
    }
    p.add_footer_item("←→↑↓", "Browse")
        .add_footer_item("Tab", "Menu");
    p
}
pub(super) fn catalog() -> Section<State, Action> {
    let mut root = Section::new("Catalog");
    for category in ["Electronics", "Fashion", "Home"] {
        let mut sec = Section::new(category);
        let (children, direct): (&[(&str, &[&str])], &[&str]) = match category {
            "Electronics" => (
                &[
                    ("Phones", &["Browse", "New", "Used"]),
                    ("PCs", &["Laptop", "Desktop", "Tablet"]),
                ],
                &["Deals"],
            ),
            "Fashion" => (&[], &["Women", "Men", "Kids"]),
            _ => (
                &[("Furniture", &["Outdoor", "Indoor", "Office"])],
                &["Kitchen", "Garden"],
            ),
        };
        for &(sub, names) in children {
            let mut s = Section::new(sub);
            for &n in names {
                s.pages.push(product(vec!["Catalog", category, sub, n]));
            }
            sec.sections.push(s)
        }
        for &n in direct {
            sec.pages.push(product(vec!["Catalog", category, n]));
        }
        root.sections.push(sec)
    }
    root
}
