use std::collections::VecDeque;
use std::time::Duration;
use tuiframework::adapters::{headless, Clock, CommandSink, Input, ManualClock};
use tuiframework::ratatui::widgets::Paragraph;

fn main() -> std::io::Result<()> {
    let mut clock = ManualClock::default();
    let mut input = VecDeque::from(["ready"]);
    let mut commands = Vec::new();
    clock.advance(Duration::from_millis(16));
    commands.emit((clock.elapsed(), input.next_event().unwrap()));
    let mut screen = headless(5, 1)?;
    screen.draw(|frame| frame.render_widget(Paragraph::new(commands[0].1), frame.area()))?;
    let text: String = screen
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert_eq!(text, "ready");
    println!("{text}");
    Ok(())
}
