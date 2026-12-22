//! When the frame drawn next changes on its own: the earliest age to turn.

use groove_types::Timestamp;

impl super::Hits {
    /// An age drawn reads differently at `at`.
    pub fn turns(&mut self, at: Timestamp) {
        self.wake = Some(self.wake.map_or(at, |one| one.min(at)));
    }

    /// When the earliest age drawn turns, for the redraw it asks.
    pub fn wake(&self) -> Option<Timestamp> {
        self.wake
    }
}
