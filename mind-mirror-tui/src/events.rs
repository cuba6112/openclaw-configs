use std::time::Duration;
use crossterm::event::{self, Event};

pub struct EventHandler {
    poll_rate: Duration,
}

impl EventHandler {
    pub fn new(poll_rate_ms: u64) -> Self {
        Self {
            poll_rate: Duration::from_millis(poll_rate_ms),
        }
    }

    pub fn poll(&self, timeout: Duration) -> std::io::Result<bool> {
        event::poll(timeout)
    }

    pub fn read(&self) -> std::io::Result<Event> {
        event::read()
    }
}
