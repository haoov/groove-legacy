//! A block's items: where each one's rows start, and its rows kept under its id while its stamp holds.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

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

/// The rows each item laid, by id, with the stamp they were laid at; kept across frames at one width.
pub type Kept<T> = Rc<RefCell<HashMap<u64, (u64, Laid<T>)>>>;

/// How many items one piece of the laid rows covers.
const CHUNK: usize = 256;
/// How many items it keeps across frames before it drops them all.
const CAP: usize = 8192;

/// Where a block's items start: answered by the block, or counted here with their ids.
#[derive(Debug)]
enum Index {
    Own,
    Counted {
        items: Vec<Item>,
        starts: Vec<usize>,
        found: HashMap<u64, usize>,
    },
}

type Chunk<T> = Box<[OnceCell<Laid<T>>]>;

/// A block's items: where they start, the rows laid this revision, and those kept across.
#[derive(Debug)]
pub struct Items<T> {
    index: Index,
    /// The stamp of the whole block.
    pub stamp: u64,
    pub len: usize,
    /// Every row the block lays.
    pub size: usize,
    laid: Box<[OnceCell<Chunk<T>>]>,
    kept: Kept<T>,
}

impl<T: Clone> Items<T> {
    /// Block `at`'s items at `stamp`, keeping from `was` the starts and rows that still hold.
    pub fn of<B: Blocks<Target = T>>(
        blocks: &B,
        (at, stamp): (usize, u64),
        was: Option<&Self>,
    ) -> Self {
        let kept = was.map(|one| one.kept.clone()).unwrap_or_default();
        let Some(len) = blocks.items(at) else {
            return Self::built(blocks.itemed(at), stamp);
        };
        if blocks.keeps_starts(at) {
            let size = blocks.size(at).unwrap_or_default();
            return Self::empty(Index::Own, (stamp, len, size), kept);
        }
        let items: Vec<Item> = (0..len).map(|n| blocks.item(at, n)).collect();
        let mut out = Self::empty(Index::Own, (stamp, len, 0), kept);
        let (mut starts, from) = prefix(was, &items);
        let mut found = HashMap::with_capacity(len);
        for (n, item) in items.iter().enumerate() {
            found.entry(item.id).or_insert(n);
            if n < from {
                continue;
            }
            let size = match blocks.item_size(at, n) {
                Some(size) => size,
                None => out.rows(n, *item, || blocks.item_rows(at, n)).len(),
            };
            starts.push(starts[n] + size);
        }
        out.size = starts.last().copied().unwrap_or_default();
        out.index = Index::Counted {
            items,
            starts,
            found,
        };
        out
    }

    fn empty(index: Index, (stamp, len, size): (u64, usize, usize), kept: Kept<T>) -> Self {
        let laid = (0..len.div_ceil(CHUNK)).map(|_| OnceCell::new()).collect();
        Self {
            index,
            stamp,
            len,
            size,
            laid,
            kept,
        }
    }

    /// `itemed`'s items, laid already, all at `stamp`.
    fn built(itemed: super::Itemed<'_, T>, stamp: u64) -> Self {
        let len = itemed.len();
        let mut out = Self::empty(Index::Own, (stamp, len, 0), Kept::default());
        let (mut items, mut starts, mut found) = (Vec::new(), vec![0], HashMap::new());
        for (n, (id, rows)) in itemed.into_iter().enumerate() {
            starts.push(starts[n] + rows.len());
            items.push(Item::new(id, stamp));
            found.entry(id).or_insert(n);
            _ = out.slot(n).map(|one| one.set(owned(rows)));
        }
        out.size = starts.last().copied().unwrap_or_default();
        out.index = Index::Counted {
            items,
            starts,
            found,
        };
        out
    }

    fn slot(&self, n: usize) -> Option<&OnceCell<Laid<T>>> {
        let chunk = self.laid.get(n / CHUNK)?;
        let chunk = chunk.get_or_init(|| (0..CHUNK).map(|_| OnceCell::new()).collect());
        chunk.get(n % CHUNK)
    }

    /// Item `n`'s rows: laid this revision, kept from before while its stamp holds, or laid by `lay`.
    pub fn rows<'r>(
        &self,
        n: usize,
        item: Item,
        lay: impl FnOnce() -> Vec<Row<'r, T>>,
    ) -> &[Row<'static, T>] {
        let Some(slot) = self.slot(n) else {
            return &[];
        };
        slot.get_or_init(|| {
            let kept = self.kept.borrow().get(&item.id).cloned();
            if let Some((_, laid)) = kept.filter(|(stamp, _)| *stamp == item.stamp) {
                return laid;
            }
            let laid = owned(lay());
            let mut kept = self.kept.borrow_mut();
            if kept.len() >= CAP {
                kept.clear();
            }
            kept.insert(item.id, (item.stamp, laid.clone()));
            laid
        })
    }

    /// Item `n`, as counted here or as block `at` tells it.
    pub fn item<B: Blocks<Target = T>>(&self, (blocks, at): (&B, usize), n: usize) -> Item {
        match &self.index {
            Index::Counted { items, .. } => items[n],
            Index::Own => blocks.item(at, n),
        }
    }

    /// The first row of item `n`; the row past the last for `n` past the last item.
    pub fn start<B: Blocks<Target = T>>(&self, (blocks, at): (&B, usize), n: usize) -> usize {
        match &self.index {
            _ if n >= self.len => self.size,
            Index::Counted { starts, .. } => starts[n],
            Index::Own => blocks.item_start(at, n).unwrap_or(self.size),
        }
    }

    /// The item row `row` stands in, and its row in the item.
    pub fn at<B: Blocks<Target = T>>(
        &self,
        (blocks, at): (&B, usize),
        row: usize,
    ) -> (usize, usize) {
        match &self.index {
            Index::Counted { starts, .. } => {
                let n = starts[..self.len].partition_point(|one| *one <= row) - 1;
                (n, row - starts[n])
            }
            Index::Own => blocks.item_at(at, row).unwrap_or((0, row)),
        }
    }

    /// The item whose id is `id`.
    pub fn find<B: Blocks<Target = T>>(&self, (blocks, at): (&B, usize), id: u64) -> Option<usize> {
        match &self.index {
            Index::Counted { found, .. } => found.get(&id).copied(),
            Index::Own => blocks.item_of(at, id),
        }
    }

    /// The items laid this revision, with their rows.
    #[cfg(any(test, feature = "sound"))]
    pub fn laid(&self) -> impl Iterator<Item = (usize, &[Row<'static, T>])> {
        let chunks = self.laid.iter().enumerate();
        let chunks = chunks.filter_map(|(no, one)| Some((no * CHUNK, one.get()?)));
        chunks.flat_map(|(base, chunk)| {
            let cells = chunk.iter().enumerate();
            cells.filter_map(move |(at, one)| Some((base + at, &one.get()?[..])))
        })
    }
}

/// The starts `was` counted for the items `items` begin with, and how many those are.
fn prefix<T>(was: Option<&Items<T>>, items: &[Item]) -> (Vec<usize>, usize) {
    let Some(Index::Counted {
        items: old, starts, ..
    }) = was.map(|one| &one.index)
    else {
        return (vec![0], 0);
    };
    let same = old.iter().zip(items).take_while(|(a, b)| a == b).count();
    (starts[..=same].to_vec(), same)
}
