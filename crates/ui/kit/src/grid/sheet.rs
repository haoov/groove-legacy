//! Blocks built ahead of the frame, each a key over its items, all read at one revision.

use std::collections::HashMap;
use std::rc::Rc;

use super::items::{Item, Itemed};
use super::{Blocks, Row};

/// Each item's own stamp, by its block's key and its id.
pub type Stamps = HashMap<(u64, u64), u64>;

/// The blocks, each under its key, the revision they were built at, and the items stamped apart.
pub struct Sheet<T> {
    pub blocks: Rc<Vec<(u64, Itemed<'static, T>)>>,
    pub revision: u64,
    pub stamps: Rc<Stamps>,
}

impl<T> Sheet<T> {
    /// `blocks`, every item at `revision`.
    pub fn new(blocks: Rc<Vec<(u64, Itemed<'static, T>)>>, revision: u64) -> Self {
        let stamps = Rc::default();
        Self {
            blocks,
            revision,
            stamps,
        }
    }
}

impl<T: Clone + PartialEq + std::fmt::Debug> Blocks for Sheet<T> {
    type Target = T;

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_, T>> {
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

    fn items(&self, at: usize) -> Option<usize> {
        Some(self.blocks[at].1.len())
    }

    fn item(&self, at: usize, n: usize) -> Item {
        let (key, id) = (self.blocks[at].0, self.blocks[at].1[n].0);
        let stamp = self.stamps.get(&(key, id)).copied();
        Item::new(id, stamp.unwrap_or(self.revision))
    }

    fn item_rows(&self, at: usize, n: usize) -> Vec<Row<'_, T>> {
        #[cfg(any(test, feature = "sound"))]
        if !super::sound::checking() {
            LAID.with(|one| one.borrow_mut().push(self.blocks[at].1[n].0));
        }
        self.blocks[at].1[n].1.clone()
    }

    fn item_size(&self, at: usize, n: usize) -> Option<usize> {
        Some(self.blocks[at].1[n].1.len())
    }
}

/// How many rows `items` hold.
pub fn rows<T>(items: &Itemed<T>) -> usize {
    items.iter().map(|(_, rows)| rows.len()).sum()
}

#[cfg(any(test, feature = "sound"))]
thread_local! {
    static LAID: std::cell::RefCell<Vec<u64>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The ids of the sheets' items laid on this thread so far.
#[cfg(any(test, feature = "sound"))]
pub fn laid_ids() -> Vec<u64> {
    LAID.with(|one| one.borrow().clone())
}
