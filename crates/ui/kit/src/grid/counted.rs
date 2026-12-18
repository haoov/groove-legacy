//! Where each block's rows start and the items it laid, kept across frames under its stamp.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::Blocks;
use super::items::Items;
use super::row::Row;

/// An item's rows, laid out once for its stamp and width.
pub type Laid<T> = Rc<[Row<'static, T>]>;

/// Where each block's rows start, then the row past the last; each block's key and items.
#[derive(Debug)]
pub struct Counts<T> {
    pub starts: Vec<usize>,
    pub keys: Vec<u64>,
    found: HashMap<u64, usize>,
    pub items: Vec<Rc<Items<T>>>,
    revision: u64,
    cols: usize,
}

impl<T> Counts<T> {
    pub fn find(&self, key: u64) -> Option<usize> {
        self.found.get(&key).copied()
    }
}

/// Counts `blocks` at `cols`, keeping from `was` what each block's stamp and items still hold.
pub fn count<B: Blocks>(
    blocks: &B,
    cols: usize,
    was: Option<&Counts<B::Target>>,
) -> Counts<B::Target> {
    let revision = blocks.revision();
    let total = blocks.count();
    let was = was.filter(|one| one.cols == cols);
    let mut counts = Counts {
        starts: Vec::with_capacity(total + 1),
        keys: Vec::with_capacity(total),
        found: HashMap::with_capacity(total),
        items: Vec::with_capacity(total),
        revision,
        cols,
    };
    let mut at = 0;
    for block in 0..total {
        let (key, stamp) = (blocks.key(block), blocks.stamp(block).unwrap_or(revision));
        let before = was.and_then(|one| Some(&one.items[one.find(key)?]));
        let items = match before.filter(|one| one.stamp == stamp) {
            Some(held) => held.clone(),
            None => Rc::new(Items::of(blocks, (block, stamp), before.map(|one| &**one))),
        };
        counts.starts.push(at);
        counts.keys.push(key);
        counts.found.entry(key).or_insert(block);
        at += items.size;
        counts.items.push(items);
    }
    counts.starts.push(at);
    counts
}

pub fn owned<T: Clone>(rows: Vec<Row<'_, T>>) -> Laid<T> {
    rows.into_iter().map(Row::owned).collect()
}

/// The counts last made, kept while the blocks' revision and the width hold.
#[derive(Debug)]
pub struct Counted<T> {
    kept: RefCell<Option<Rc<Counts<T>>>>,
}

impl<T> Default for Counted<T> {
    fn default() -> Self {
        Self {
            kept: RefCell::new(None),
        }
    }
}

impl<T: Clone> Counted<T> {
    pub fn of<B: Blocks<Target = T>>(&self, blocks: &B, cols: usize) -> Rc<Counts<T>> {
        let mut kept = self.kept.borrow_mut();
        let revision = blocks.revision();
        if let Some(was) = kept.as_ref()
            && (was.revision, was.cols) == (revision, cols)
        {
            return was.clone();
        }
        let counts = Rc::new(count(blocks, cols, kept.as_deref()));
        *kept = Some(counts.clone());
        counts
    }
}

impl<T> Clone for Counted<T> {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl<T> PartialEq for Counted<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
