//! The rows one block lays out, with what they are laid out from.

use super::fold::Fold;
use super::items::Itemed;
use super::key_of;
use super::row::{Folding, Row};

pub(crate) struct Out<'a, 's, S> {
    pub rows: Vec<Row<'a>>,
    pub seen: &'s S,
    /// The fold every row pushed takes unless it has its own.
    pub fold: Option<Folding>,
    /// The item each row stands in, by its id.
    ids: Vec<u64>,
    id: u64,
}

impl<'a, 's, S> Out<'a, 's, S> {
    pub(crate) fn new(seen: &'s S) -> Self {
        Self {
            rows: Vec::new(),
            seen,
            fold: None,
            ids: Vec::new(),
            id: 0,
        }
    }

    /// The rows pushed from now on stand for `id`.
    pub(crate) fn item(&mut self, id: impl std::hash::Hash) {
        self.id = key_of(id);
    }

    /// The rows, each run under one id an item, an id met again taken anew.
    pub(crate) fn itemed(self) -> Itemed<'a> {
        let mut out: Itemed = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut last = None;
        let mut ids = self.ids;
        ids.resize(self.rows.len(), ids.last().copied().unwrap_or_default());
        for (id, row) in ids.into_iter().zip(self.rows) {
            match out.last_mut() {
                Some((_, rows)) if last == Some(id) => rows.push(row),
                _ => {
                    last = Some(id);
                    let mut id = id;
                    while !seen.insert(id) {
                        id = key_of(id);
                    }
                    out.push((id, vec![row]));
                }
            }
        }
        out
    }

    pub(crate) fn push(&mut self, mut row: Row<'a>) {
        if row.fold.is_none() {
            row.fold.clone_from(&self.fold);
        }
        self.rows.push(row);
        self.ids.push(self.id);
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
