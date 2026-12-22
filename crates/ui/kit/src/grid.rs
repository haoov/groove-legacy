//! Rows on a character grid, laid out a block at a time: every row one line high, every
//! character one cell wide. A view builds its rows; the pane draws, walks and copies them.

pub mod cells;
mod chain;
mod column;
pub mod counted;
pub mod field;
pub mod fold;
pub mod ink;
pub mod items;
mod keyed;
pub mod motion;
pub mod overlay;
pub mod paint;
pub mod prose;
pub mod row;
pub mod rule;
pub mod said;
pub mod search;
pub mod sheet;
pub mod sight;
pub mod since;
#[cfg(any(test, feature = "sound"))]
pub mod sound;
mod span;
pub mod status;
pub mod table;

use std::rc::Rc;

pub use cells::width;
pub use column::here_ground;
pub use counted::Counted;
use counted::Counts;
pub use field::{Choice, Field, Typed};
pub use fold::{Fold, Look};
pub use ink::{Ink, Pen};
pub use items::{Item, Itemed, whole};
pub use paint::paint;
pub use row::{Face, Folding, Ground, Row, RowKey, Span};
pub use said::Said;
pub use sheet::Sheet;
pub use sight::Sight;
pub use since::{AGED, PAST, Since};
pub use status::{badge, status, tab};
pub use table::{Cached, Table, Widths};

/// The targets the grid's parts make: a card's fold, a link, a column's sort and its edge.
pub trait Aim: Clone + PartialEq {
    fn card(key: String) -> Self;
    fn link(url: String) -> Self;
    fn sort(label: String) -> Self;
    fn edge(label: String) -> Self;
}

/// A row held: its block, and its row in the block.
pub type Held = (usize, usize);

/// What names a block, as its key.
pub fn key_of(name: impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

/// What a grid is made of: blocks, each laying out its own rows.
pub trait Blocks {
    /// What a click on one of its rows names.
    type Target: Clone + PartialEq + std::fmt::Debug;
    fn count(&self) -> usize;
    /// Block `at`'s rows when it is one item, the blank that closes it included.
    fn lines(&self, _at: usize) -> Vec<Row<'_, Self::Target>> {
        Vec::new()
    }
    /// How many rows block `at` lays out, when it knows without laying them.
    fn size(&self, _at: usize) -> Option<usize> {
        None
    }
    /// Whether `{` `}` stop on block `at`.
    fn heads(&self, _at: usize) -> bool {
        true
    }
    /// What block `at` stands for, kept while the blocks around it come and go.
    fn key(&self, at: usize) -> u64 {
        at as u64
    }
    /// The revision of all the rows read from.
    fn revision(&self) -> u64;
    /// The revision of what block `at` reads, when it moves apart from the rest.
    fn stamp(&self, _at: usize) -> Option<u64> {
        None
    }
    /// How many items block `at` holds, when it counts them without laying them; else `itemed`.
    fn items(&self, at: usize) -> Option<usize> {
        self.size(at).map(|_| 1)
    }
    /// Item `n` of block `at`: its id, unique in the block, and the revision of what it reads.
    fn item(&self, at: usize, n: usize) -> Item {
        let stamp = self.stamp(at).unwrap_or_else(|| self.revision());
        Item::new(n as u64, stamp)
    }
    /// The rows of item `n` of block `at`.
    fn item_rows(&self, at: usize, n: usize) -> Vec<Row<'_, Self::Target>> {
        let mut items = self.itemed(at).into_iter();
        items.nth(n).map(|(_, rows)| rows).unwrap_or_default()
    }
    /// How many rows item `n` of block `at` lays, when it knows without laying them.
    fn item_size(&self, at: usize, n: usize) -> Option<usize> {
        self.size(at)
            .filter(|_| n == 0 && self.items(at) == Some(1))
    }
    /// Whether block `at` answers `size`, `item_at`, `item_start` and `item_of` itself.
    fn keeps_starts(&self, _at: usize) -> bool {
        false
    }
    /// The item row `row` of block `at` stands in, and its row in the item.
    fn item_at(&self, _at: usize, _row: usize) -> Option<(usize, usize)> {
        None
    }
    /// The first row of item `n` of block `at`.
    fn item_start(&self, _at: usize, _n: usize) -> Option<usize> {
        None
    }
    /// The item of block `at` whose id is `id`.
    fn item_of(&self, at: usize, id: u64) -> Option<usize> {
        (0..self.items(at)?).find(|n| self.item(at, *n).id == id)
    }
    /// Block `at`'s rows split into items by what each stands for, when it lays them together.
    fn itemed(&self, at: usize) -> Itemed<'_, Self::Target> {
        whole(self.lines(at))
    }
}

/// The blocks, where each one's rows start, and the rows they laid.
pub struct Grid<B: Blocks> {
    pub blocks: B,
    counts: Rc<Counts<B::Target>>,
    /// The first rows, which stay at the top while the rest scroll.
    pub pinned: usize,
}

impl<B: Blocks> Grid<B> {
    /// The grid laid out with nothing kept.
    #[cfg(any(test, feature = "sound"))]
    pub fn new(blocks: B) -> Self {
        let counts = Rc::new(counted::count(&blocks, 0, None));
        Self::of(blocks, counts)
    }

    /// The grid at `cols`, its rows kept in `counted` while their revision holds.
    pub fn kept(blocks: B, counted: &Counted<B::Target>, cols: usize) -> Self {
        let counts = counted.of(&blocks, cols);
        Self::of(blocks, counts)
    }

    fn of(blocks: B, counts: Rc<Counts<B::Target>>) -> Self {
        let grid = Self {
            blocks,
            counts,
            pinned: 0,
        };
        #[cfg(any(test, feature = "sound"))]
        sound::sound(&grid);
        grid
    }

    pub fn pinning(self, pinned: usize) -> Self {
        Self { pinned, ..self }
    }

    pub fn len(&self) -> usize {
        self.counts.starts.last().copied().unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The row `held` names, kept inside its block.
    pub fn row_of(&self, (block, row): Held) -> Option<usize> {
        let starts = &self.counts.starts;
        let start = *starts.get(block).filter(|_| block + 1 < starts.len())?;
        let end = starts[block + 1];
        (end > start).then(|| (start + row).min(end - 1))
    }

    pub fn held(&self, row: usize) -> Option<Held> {
        let block = self.block_of(row)?;
        Some((block, row - self.counts.starts[block]))
    }

    fn block_of(&self, row: usize) -> Option<usize> {
        let starts = &self.counts.starts;
        (row < self.len()).then(|| starts.partition_point(|one| *one <= row) - 1)
    }

    /// Row `row` of block `at`.
    fn row_in(&self, at: usize, row: usize) -> Option<&Row<'static, B::Target>> {
        let items = &self.counts.items[at];
        let source = (&self.blocks, at);
        let (n, inside) = items.at(source, row);
        let item = items.item(source, n);
        items
            .rows(n, item, || self.blocks.item_rows(at, n))
            .get(inside)
    }

    /// The first row of every block `{` `}` stop on.
    pub fn heads(&self) -> Vec<usize> {
        let count = self.counts.keys.len();
        let heads = (0..count).filter(|at| self.blocks.heads(*at));
        heads.map(|at| self.counts.starts[at]).collect()
    }

    /// Row `row`, and the block it stands in.
    pub fn line(&self, row: usize) -> Option<(&Row<'static, B::Target>, usize)> {
        let block = self.block_of(row)?;
        let at = row - self.counts.starts[block];
        Some((self.row_in(block, at)?, block))
    }

    /// The rows in `range`, each beside its row.
    pub fn rows(&self, range: std::ops::Range<usize>) -> Vec<(usize, &Row<'static, B::Target>)> {
        let mut out = Vec::new();
        let Some(mut block) = self.block_of(range.start) else {
            return out;
        };
        while block < self.counts.keys.len() && self.counts.starts[block] < range.end {
            let (start, end) = (self.counts.starts[block], self.counts.starts[block + 1]);
            let shown = range.start.max(start)..range.end.min(end);
            out.extend(shown.filter_map(|at| Some((at, self.row_in(block, at - start)?))));
            block += 1;
        }
        out
    }

    /// The head that stays at the top while its fold's body scrolls under it.
    pub fn stuck(&self, sight: Sight, scroll: f32) -> Option<usize> {
        let top = sight.seen(scroll).start;
        let fold = self.line(top)?.0.fold.as_ref().filter(|one| !one.head)?;
        let head = self.head_of(top, &fold.target)?;
        (head < top && head >= self.pinned).then_some(head)
    }

    /// The scroll nearest `scroll` that keeps row `row` out from under a stuck head.
    pub fn clear(&self, sight: Sight, (row, scroll): (usize, f32)) -> f32 {
        let under = sight.y(row, scroll) - sight.head() - sight.line;
        match self.stuck(sight, scroll) {
            Some(head) if head != row && under < 0.0 => (scroll - under).min(sight.extent()),
            _ => scroll,
        }
    }

    /// The head of the fold `target`, at row `row` or the nearest over it.
    pub fn head_of(&self, row: usize, target: &B::Target) -> Option<usize> {
        let heads = |one: &Row<B::Target>| {
            one.fold
                .as_ref()
                .is_some_and(|f| f.head && f.target == *target)
        };
        let mut block = self.block_of(row)?;
        loop {
            if self.blocks.keeps_starts(block) {
                block = block.checked_sub(1)?;
                continue;
            }
            let (start, end) = (self.counts.starts[block], self.counts.starts[block + 1]);
            let over = (start..(row + 1).min(end)).rev();
            let rows = over.filter_map(|at| Some((at, self.row_in(block, at - start)?)));
            if let Some((at, _)) = rows.into_iter().find(|(_, one)| heads(one)) {
                return Some(at);
            }
            block = block.checked_sub(1)?;
        }
    }
}
