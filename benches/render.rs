use std::{
    hint::black_box,
    time::{Duration, Instant},
};
use tuiframework::{
    layout::{Cell, Row},
    overlays::{info, Overlay},
    page::Page,
    ratatui::{buffer::Buffer, layout::Rect},
    tabapp::{Msg, NavPosition, Section, TabApp},
};

const ITERATIONS: u32 = 64;
const SCREEN: Rect = Rect::new(0, 0, 160, 48);

fn app(position: NavPosition) -> TabApp {
    let mut app = TabApp::default();
    for (section, names) in [("A", &["a1", "a2"][..]), ("B", &["b1"][..])] {
        let mut group = Section::new(section);
        group
            .pages
            .extend(names.iter().map(|name| Page::new(*name)));
        app.add_section(group).unwrap();
    }
    app.add_page(Page::new("Settings")).unwrap();
    app.set_header(|grid, _| grid.push(Row::new().cell(Cell::new(1, 1).text("HEADER BAND"))));
    app.model.nav_auto_hide = false;
    app.model.nav_position = position;
    app.update(Msg::Resize(SCREEN.width, SCREEN.height), Duration::ZERO);
    app
}

fn measure(name: &str, mut operation: impl FnMut()) {
    let started = Instant::now();
    for _ in 0..ITERATIONS {
        operation()
    }
    println!(
        "{name}: {} ns/op ({ITERATIONS} iterations)",
        started.elapsed().as_nanos() / u128::from(ITERATIONS)
    );
}

fn measure_view(name: &str, app: &TabApp) {
    let frame = || {
        let mut buffer = Buffer::empty(SCREEN);
        app.render(SCREEN, &mut buffer);
        buffer
    };
    let expected = frame();
    measure(name, || {
        black_box(frame());
    });
    assert_eq!(
        frame(),
        expected,
        "{name} changed the frame across identical renders"
    );
}

fn main() {
    let mut top = app(NavPosition::Top);
    measure_view("top navigation", &top);
    measure_view("side navigation", &app(NavPosition::Left));
    for (title, size, z) in [("One", 80, 1), ("Two", 50, 2)] {
        let mut modal = Overlay::modal();
        modal
            .set_title(title)
            .set_exit_key("esc")
            .set_size(size)
            .set_z_index(z);
        top.show(modal, Duration::ZERO).unwrap();
    }
    top.show(info("hello"), Duration::ZERO).unwrap();
    measure_view("three overlays", &top);
    let mut keys = app(NavPosition::Top);
    measure("tab and right", || {
        for key in ["tab", "right"] {
            black_box(keys.update(Msg::Key(key.into()), Duration::ZERO));
        }
    });
}
