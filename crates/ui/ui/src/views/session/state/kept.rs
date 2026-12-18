//! What the code surface built in the last frames, kept while it still holds.

use crate::views::session::{diff, files};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Kept {
    pub painted: diff::painted::Painted,
    pub shown: diff::shown::Shown,
    pub walked: files::walked::Walked,
    pub wrapping: diff::wrapping::Wrapping,
    pub spoken: diff::popup::Spoken,
    pub blocked: diff::blocks::Blocked,
    pub compacted: diff::wrap::Compacted,
    /// The file view's rows on the grid.
    pub file_counted: crate::views::grid::Counted,
}
