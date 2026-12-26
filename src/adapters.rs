//! Deterministic input, time, command and rendering adapters.
use std::collections::VecDeque;
use std::io;
use std::time::{Duration, Instant};

use ratatui::backend::TestBackend;
use ratatui::Terminal;

pub trait Clock {
    fn elapsed(&self) -> Duration;
}

#[derive(Debug)]
pub struct SystemClock(Instant);

impl Default for SystemClock {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl Clock for SystemClock {
    fn elapsed(&self) -> Duration {
        self.0.elapsed()
    }
}

#[derive(Default, Debug, Clone)]
pub struct ManualClock(Duration);

impl Clock for ManualClock {
    fn elapsed(&self) -> Duration {
        self.0
    }
}

impl ManualClock {
    pub fn advance(&mut self, amount: Duration) {
        self.0 = self.0.saturating_add(amount);
    }
}

pub trait Input<E> {
    fn next_event(&mut self) -> Option<E>;
}

impl<E> Input<E> for VecDeque<E> {
    fn next_event(&mut self) -> Option<E> {
        self.pop_front()
    }
}

pub trait CommandSink<C> {
    fn emit(&mut self, command: C);
}

impl<C> CommandSink<C> for Vec<C> {
    fn emit(&mut self, command: C) {
        self.push(command);
    }
}

pub fn headless(width: u16, height: u16) -> io::Result<Terminal<TestBackend>> {
    Terminal::new(TestBackend::new(width, height))
}
