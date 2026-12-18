//! Blocks built ahead of the frame, each a key over its items, all read at one revision.

use std::rc::Rc;

use super::items::{Item, Itemed};
use super::{Blocks, Row};

/// The blocks, each under its key, and the revision they were built at.
pub(crate) struct Sheet {
    pub blocks: Rc<Vec<(u64, Itemed<'static>)>>,
    pub revision: u64,
}

impl Blocks for Sheet {
    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        let items = self.blocks[at].1.iter();
        items.flat_map(|(_, rows)| rows.iter().cloned()).collect()
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(rows(&self.blocks[at].1))
    }

    fn key(&self, at: usize) -> u64 {
        self.blocks[at].0
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn items(&self, at: usize) -> Option<Vec<Item>> {
        let items = self.blocks[at].1.iter();
        Some(items.map(|(id, _)| Item::new(*id, self.revision)).collect())
    }

    fn item(&self, at: usize, item: usize) -> Vec<Row<'_>> {
        self.blocks[at].1[item].1.clone()
    }

    fn item_size(&self, at: usize, item: usize) -> Option<usize> {
        Some(self.blocks[at].1[item].1.len())
    }
}

/// How many rows `items` hold.
pub(crate) fn rows(items: &Itemed) -> usize {
    items.iter().map(|(_, rows)| rows.len()).sum()
}
