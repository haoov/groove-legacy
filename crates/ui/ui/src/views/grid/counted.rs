//! Where each block's rows start and the rows it laid, kept across frames under its stamp.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::Blocks;
use super::row::Row;

/// A block's rows, laid out once for its stamp and width.
pub(crate) type Laid = Rc<[Row<'static>]>;

/// Where each block's rows start, then the row past the last; each block's key, stamp and rows.
#[derive(Debug)]
pub(crate) struct Counts {
    pub starts: Vec<usize>,
    pub keys: Vec<u64>,
    stamps: Vec<u64>,
    found: HashMap<u64, usize>,
    laid: Vec<OnceCell<Laid>>,
    revision: u64,
    cols: usize,
}

impl Counts {
    pub(crate) fn find(&self, key: u64) -> Option<usize> {
        self.found.get(&key).copied()
    }

    /// Block `at`'s rows, laid out by `lay` the first time they are asked for.
    pub(crate) fn laid<'r>(
        &self,
        at: usize,
        lay: impl FnOnce() -> Vec<Row<'r>>,
    ) -> &[Row<'static>] {
        self.laid[at].get_or_init(|| lay().into_iter().map(Row::owned).collect())
    }

    /// Block `at`'s rows, when they are laid already.
    #[cfg(test)]
    pub(crate) fn kept_rows(&self, at: usize) -> Option<&[Row<'static>]> {
        self.laid[at].get().map(|one| &one[..])
    }

    /// The rows block `key` laid, while its stamp and the width hold.
    fn kept(&self, key: u64, (stamp, cols): (u64, usize)) -> Option<Laid> {
        let at = self.find(key)?;
        let held = self.stamps[at] == stamp && self.cols == cols;
        held.then(|| self.laid[at].get().cloned()).flatten()
    }
}

/// Counts `blocks` at `cols`, keeping the rows of every block whose stamp held since `was`.
pub(crate) fn count<B: Blocks>(blocks: &B, cols: usize, was: Option<&Counts>) -> Counts {
    let revision = blocks.revision();
    let total = blocks.count();
    let mut counts = Counts {
        starts: Vec::with_capacity(total + 1),
        keys: Vec::with_capacity(total),
        stamps: Vec::with_capacity(total),
        found: HashMap::with_capacity(total),
        laid: Vec::with_capacity(total),
        revision,
        cols,
    };
    let mut at = 0;
    for block in 0..total {
        let (key, stamp) = (blocks.key(block), blocks.stamp(block).unwrap_or(revision));
        let cell = OnceCell::new();
        if let Some(rows) = was.and_then(|one| one.kept(key, (stamp, cols))) {
            _ = cell.set(rows);
        }
        counts.starts.push(at);
        counts.keys.push(key);
        counts.stamps.push(stamp);
        counts.found.entry(key).or_insert(block);
        counts.laid.push(cell);
        at += match blocks.size(block) {
            Some(size) => size,
            None => counts.laid(block, || blocks.lines(block)).len(),
        };
    }
    counts.starts.push(at);
    counts
}

/// The counts last made, kept while the blocks' revision and the width hold.
#[derive(Debug, Default)]
pub struct Counted {
    kept: RefCell<Option<Rc<Counts>>>,
}

impl Counted {
    pub(crate) fn of<B: Blocks>(&self, blocks: &B, cols: usize) -> Rc<Counts> {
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

impl Clone for Counted {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Counted {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
