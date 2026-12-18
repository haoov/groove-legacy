//! A block laid an item at a time: each item's rows kept under its id while its stamp holds.

use std::cell::OnceCell;
use std::collections::HashMap;

use super::Blocks;
use super::counted::{Laid, owned};
use super::row::Row;

/// A block's rows built together, each run of them an item under its id.
pub type Itemed<'a, T> = Vec<(u64, Vec<Row<'a, T>>)>;

/// `rows` as one item.
pub fn whole<T>(rows: Vec<Row<'_, T>>) -> Itemed<'_, T> {
    vec![(0, rows)]
}

/// One item of a block: what it stands for, and the revision of what it reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: u64,
    pub stamp: u64,
}

impl Item {
    pub fn new(id: u64, stamp: u64) -> Self {
        Self { id, stamp }
    }
}

/// A block's items: their ids and stamps, where each one's rows start, and the rows laid.
#[derive(Debug)]
pub struct Items<T> {
    items: Vec<Item>,
    pub starts: Vec<usize>,
    found: HashMap<u64, usize>,
    laid: Vec<OnceCell<Laid<T>>>,
}

impl<T: Clone> Items<T> {
    /// Block `at`'s `items`, keeping from `was` the rows of every item whose stamp held.
    pub fn of<B: Blocks<Target = T>>(
        blocks: &B,
        at: usize,
        items: Vec<Item>,
        was: Option<&Items<T>>,
    ) -> Self {
        let mut starts = Vec::with_capacity(items.len() + 1);
        let mut found = HashMap::with_capacity(items.len());
        let mut laid = Vec::with_capacity(items.len());
        let mut row = 0;
        for (no, item) in items.iter().enumerate() {
            let cell = was
                .and_then(|one| one.kept(*item))
                .map_or_else(OnceCell::new, OnceCell::from);
            starts.push(row);
            row += match blocks.item_size(at, no) {
                Some(size) => size,
                None => cell.get_or_init(|| owned(blocks.item(at, no))).len(),
            };
            found.entry(item.id).or_insert(no);
            laid.push(cell);
        }
        starts.push(row);
        Self {
            items,
            starts,
            found,
            laid,
        }
    }

    /// `itemed`'s items, laid already, all at `stamp`.
    pub fn built(itemed: Itemed<'_, T>, stamp: u64) -> Self {
        let mut starts = Vec::with_capacity(itemed.len() + 1);
        let (mut items, mut found, mut laid) = (Vec::new(), HashMap::new(), Vec::new());
        let mut row = 0;
        for (no, (id, rows)) in itemed.into_iter().enumerate() {
            starts.push(row);
            row += rows.len();
            items.push(Item::new(id, stamp));
            found.entry(id).or_insert(no);
            laid.push(OnceCell::from(owned(rows)));
        }
        starts.push(row);
        Self {
            items,
            starts,
            found,
            laid,
        }
    }

    /// The rows item `item` laid, while its stamp holds.
    fn kept(&self, item: Item) -> Option<Laid<T>> {
        let no = *self.found.get(&item.id)?;
        let held = self.items[no].stamp == item.stamp;
        held.then(|| self.laid[no].get().cloned()).flatten()
    }

    #[cfg(any(test, feature = "sound"))]
    pub fn ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.items.iter().map(|one| one.id)
    }

    /// The item whose id is `id`.
    pub fn find(&self, id: u64) -> Option<usize> {
        self.found.get(&id).copied()
    }

    /// How many rows item `no` lays.
    pub fn size(&self, no: usize) -> usize {
        self.starts[no + 1] - self.starts[no]
    }

    /// The item row `row` of the block stands in, and its row in the item.
    pub fn at(&self, row: usize) -> (usize, usize) {
        let no = self.starts[..self.items.len()].partition_point(|one| *one <= row) - 1;
        (no, row - self.starts[no])
    }

    pub fn id(&self, no: usize) -> u64 {
        self.items[no].id
    }

    /// Item `no`'s rows, laid by `lay` the first time they are asked for.
    pub fn rows<'r>(&self, no: usize, lay: impl FnOnce() -> Vec<Row<'r, T>>) -> &[Row<'static, T>] {
        self.laid[no].get_or_init(|| owned(lay()))
    }

    /// The items laid so far, with their rows.
    #[cfg(any(test, feature = "sound"))]
    pub fn laid(&self) -> impl Iterator<Item = (usize, &[Row<'static, T>])> {
        let laid = self.laid.iter().enumerate();
        laid.filter_map(|(no, one)| Some((no, &one.get()?[..])))
    }
}
