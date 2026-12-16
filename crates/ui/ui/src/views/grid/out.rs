//! The rows one block lays out, with what they are laid out from.

use super::row::{Fold, Row, RowKey};
use crate::hit::Target;

pub(crate) struct Out<'a, 's, S> {
    pub rows: Vec<Row<'a>>,
    pub seen: &'s S,
    /// The block's first row.
    pub head: RowKey,
    /// The fold every row pushed takes unless it has its own.
    pub fold: Option<Fold>,
}

impl<'a, 's, S> Out<'a, 's, S> {
    pub(crate) fn new(seen: &'s S, head: RowKey) -> Self {
        Self {
            rows: Vec::new(),
            seen,
            head,
            fold: None,
        }
    }

    pub(crate) fn push(&mut self, mut row: Row<'a>) {
        if row.fold.is_none() {
            row.fold.clone_from(&self.fold);
        }
        self.rows.push(row);
    }

    /// A row that folds the section `key` back to the block's first row.
    pub(crate) fn folding(&mut self, mut row: Row<'a>, key: &str) {
        row.fold = Some(self.fold(key));
        self.rows.push(row);
    }

    pub(crate) fn fold(&self, key: &str) -> Fold {
        Fold {
            target: Target::CardFold(key.to_string()),
            head: self.head,
        }
    }
}
