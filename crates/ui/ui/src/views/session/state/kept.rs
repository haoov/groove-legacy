//! What the code surface built in the last frames, kept while it still holds.

use crate::views::session::{diff, files};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Kept {
    pub shown: diff::shown::Shown,
    pub walked: files::walked::Walked,
    pub wrapping: diff::wrapping::Wrapping,
    pub spoken: diff::popup::Spoken,
    pub blocked: diff::blocks::Blocked,
    /// The file view's rows on the grid.
    pub file_counted: crate::views::grid::Counted,
    /// The diff's rows on the grid, the old side then the new.
    pub diff_counted: [crate::views::grid::Counted; 2],
}
