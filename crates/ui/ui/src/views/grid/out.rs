//! The rows one block lays out, with what they are laid out from.

use super::fold::Fold;
use super::row::{Folding, Row};

pub(crate) struct Out<'a, 's, S> {
    pub rows: Vec<Row<'a>>,
    pub seen: &'s S,
    /// The fold every row pushed takes unless it has its own.
    pub fold: Option<Folding>,
}

impl<'a, 's, S> Out<'a, 's, S> {
    pub(crate) fn new(seen: &'s S) -> Self {
        Self {
            rows: Vec::new(),
            seen,
            fold: None,
        }
    }

    pub(crate) fn push(&mut self, mut row: Row<'a>) {
        if row.fold.is_none() {
            row.fold.clone_from(&self.fold);
        }
        self.rows.push(row);
    }

    /// `fold`'s head `cols` wide, then what `body` pushes while it stands open.
    pub(crate) fn folded(&mut self, fold: Fold<'a>, cols: usize, body: impl FnOnce(&mut Self)) {
        let (open, back) = (fold.open, Some(fold.back()));
        self.push(fold.head(cols));
        if open {
            let kept = std::mem::replace(&mut self.fold, back);
            body(self);
            self.fold = kept;
        }
    }
}
