//! A value's state, unique in the process: a view keeps what it laid out until it changes.

use std::sync::atomic::{AtomicU64, Ordering};

static LAST: AtomicU64 = AtomicU64::new(0);

/// Two values never compare unequal for their revisions alone.
#[derive(Debug, Default, Clone, Copy)]
pub struct Revision(u64);

impl Revision {
    /// A revision no value took before.
    pub fn next() -> Self {
        Self(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl PartialEq for Revision {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Revision {}
