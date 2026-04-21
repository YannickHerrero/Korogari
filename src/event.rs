/// Crossterm event handling with tick support.
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyEvent};

/// Poll for a key event within the given tick duration.
/// Returns `None` on timeout or non-key events.
pub fn poll_key_event(tick_rate: Duration) -> Result<Option<KeyEvent>> {
    if event::poll(tick_rate)? {
        if let Event::Key(key) = event::read()? {
            return Ok(Some(key));
        }
    }
    Ok(None)
}
