#![cfg(unix)]
use std::{io, process::Command as Process, time::Duration};
use tuiframework::{
    crossterm::event::{Event, KeyCode},
    ratatui::{
        buffer::Buffer,
        layout::Rect,
        style::{Color, Style},
    },
    tabapp::{Command, MouseMode, Progress},
    terminal::{run, Application, Settings},
};
struct Probe {
    status: String,
    fail: bool,
}
impl Application for Probe {
    fn settings(&self) -> Settings {
        Settings {
            title: self.status.clone(),
            focus: true,
            mouse: MouseMode::CellMotion,
            colors: Some((Color::Rgb(20, 30, 40), Color::Rgb(1, 2, 3))),
            progress: Some((Progress::Normal, 42)),
        }
    }
    fn render(&mut self, area: Rect, b: &mut Buffer) {
        b.set_stringn(
            area.x,
            area.y,
            &self.status,
            area.width.into(),
            Style::default(),
        );
    }
    fn try_render(&mut self, area: Rect, b: &mut Buffer) -> io::Result<()> {
        if self.fail {
            return Err(io::Error::other("render failure from application"));
        }
        self.render(area, b);
        Ok(())
    }
    fn init(&mut self, _: Duration) -> Vec<Command> {
        vec![
            Command::RequestBackground,
            Command::CopyToClipboard("Dracula".into()),
        ]
    }
    fn report_background(&mut self, dark: bool, _: Duration) {
        self.status = format!("background-{dark}")
    }
    fn on_event(&mut self, e: Event, _: Duration) -> Vec<Command> {
        match e {
            Event::Resize(x, y) => self.status = format!("size-{x}-{y}"),
            Event::Key(k) => match k.code {
                KeyCode::Char('q') => return vec![Command::Quit],
                KeyCode::Char('f') => self.fail = true,
                KeyCode::Char(c) => self.status = format!("typed-{c}"),
                _ => {}
            },
            Event::Mouse(m) => self.status = format!("mouse-{}-{}", m.column, m.row),
            Event::FocusLost => self.status = "focus-lost".into(),
            _ => {}
        }
        vec![]
    }
}
#[test]
#[ignore = "invoked by terminal_modes on a pseudo-terminal"]
fn terminal_probe() {
    let result = run(&mut Probe {
        status: String::new(),
        fail: false,
    });
    if std::env::var_os("ALBIREO_EXPECT_DRAW_ERROR").is_some() {
        assert_eq!(
            result.unwrap_err().to_string(),
            "render failure from application"
        )
    } else {
        result.unwrap()
    }
}
#[test]
fn terminal_modes() {
    let status = Process::new("python3")
        .arg("conformance/runtime_pty.py")
        .arg(std::env::current_exe().unwrap())
        .status()
        .expect("python3 for the PTY driver");
    assert!(status.success());
}
