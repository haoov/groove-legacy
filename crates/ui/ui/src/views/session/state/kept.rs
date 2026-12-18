//! What the code surface built in the last frames, kept while it still holds.

use crate::views::session::{SessionUi, diff, files};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Kept {
    pub walked: files::walked::Walked,
    pub spoken: diff::popup::Spoken,
    /// Each code surface's own, by `Surface::at`.
    pub coded: [Coded; 6],
}

/// One code surface's caches.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Coded {
    pub shown: diff::shown::Shown,
    pub wrapping: diff::wrapping::Wrapping,
    pub blocked: diff::blocks::Blocked,
    /// The file view's rows on the grid.
    pub file_counted: crate::grid::Counted,
    /// The diff's rows on the grid, the old side then the new.
    pub diff_counted: [crate::grid::Counted; 2],
}

impl SessionUi {
    /// The caches of the surface drawn, or of the one with the keys.
    pub fn coded(&self) -> &Coded {
        &self.kept.coded[self.surface().at()]
    }
}
