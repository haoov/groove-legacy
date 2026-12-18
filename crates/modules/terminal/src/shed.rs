//! Each line's number since the terminal started: the lines the scrollback sheds keep theirs.

use std::sync::atomic::{AtomicU64, Ordering};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::{Term, TermMode};
use groove_types::Revision;

use crate::commands::HISTORY;

/// The bytes that drop every line kept above the screen: `ED 3` and a full reset.
const CLEARS: [&[u8]; 2] = [b"\x1b[3J", b"\x1bc"];

/// How many lines left the top of the scrollback, and the revision of the lines kept.
#[derive(Debug)]
pub(crate) struct Shed {
    lines: AtomicU64,
    kept: AtomicU64,
}

impl Default for Shed {
    fn default() -> Self {
        Self {
            lines: AtomicU64::new(0),
            kept: AtomicU64::new(Revision::next().get()),
        }
    }
}

impl Shed {
    pub fn lines(&self) -> u64 {
        self.lines.load(Ordering::Relaxed)
    }

    /// Moves when a line kept above the screen changes in place.
    pub fn kept(&self) -> u64 {
        self.kept.load(Ordering::Relaxed)
    }

    pub fn moved(&self) {
        self.kept.store(Revision::next().get(), Ordering::Relaxed);
    }

    /// Room past the limit for what `bytes` scroll in; the lines kept before them.
    pub fn open<L: EventListener>(&self, term: &mut Term<L>, bytes: &[u8]) -> usize {
        if !term.mode().contains(TermMode::ALT_SCREEN) {
            term.grid_mut().update_history(HISTORY + bytes.len().max(1));
        }
        term.history_size()
    }

    /// Drops the lines past the limit and counts them, with every line a clear in `bytes` dropped.
    pub fn close<L: EventListener>(&self, term: &mut Term<L>, (bytes, before): (&[u8], usize)) {
        let cleared = CLEARS
            .iter()
            .any(|one| bytes.windows(one.len()).any(|at| at == *one));
        if cleared {
            self.lines.fetch_add(before as u64, Ordering::Relaxed);
            self.moved();
        }
        if term.mode().contains(TermMode::ALT_SCREEN) {
            return;
        }
        let over = term.history_size().saturating_sub(HISTORY);
        if over >= bytes.len().max(1) {
            self.moved();
        }
        term.grid_mut().update_history(HISTORY);
        self.lines.fetch_add(over as u64, Ordering::Relaxed);
    }
}
