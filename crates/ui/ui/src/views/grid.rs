//! Rows on a character grid, laid out a block at a time: every row one line high, every
//! character one cell wide. A view builds its rows; the pane draws, walks and copies them.

mod chain;
mod column;
pub(crate) mod counted;
pub(crate) mod field;
pub(crate) mod fold;
mod ink;
pub(crate) mod items;
mod keyed;
pub(crate) mod lined;
mod out;
pub(crate) mod overlay;
pub(crate) mod paint;
mod pane;
pub(crate) mod prose;
pub(crate) mod row;
pub(crate) mod rule;
mod said;
pub(crate) mod sheet;
mod sight;
mod since;
#[cfg(test)]
pub(crate) mod sound;
pub(crate) mod table;
mod walk;

use std::rc::Rc;

pub(crate) use crate::components::cells::width;
pub(crate) use column::here;
pub(crate) use counted::Counted;
use counted::Counts;
pub(crate) use field::{Choice, Field, Typed};
pub(crate) use fold::{Fold, Look};
pub(crate) use ink::{Ink, Pen};
pub(crate) use items::{Item, Itemed, whole};
pub(crate) use out::Out;
pub(crate) use paint::paint;
pub(crate) use pane::{Drew, Pane, Place, drawn, kept, scrolled};
pub(crate) use row::{Face, Folding, Ground, Row, RowKey, Span};
pub(crate) use said::Said;
pub(crate) use sheet::Sheet;
pub(crate) use sight::Sight;
pub(crate) use since::{AGED, PAST, Since};
pub(crate) use table::{Cached, Table};
pub(crate) use walk::walked;

/// A row held: its block, and its row in the block.
pub type Held = (usize, usize);

/// What names a block, as its key.
pub(crate) fn key_of(name: impl std::hash::Hash) -> u64 {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    name.hash(&mut hasher);
    hasher.finish()
}

/// What a grid is made of: blocks, each laying out its own rows.
pub(crate) trait Blocks {
    fn count(&self) -> usize;
    /// Block `at`'s rows, the blank that closes it included.
    fn lines(&self, at: usize) -> Vec<Row<'_>>;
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
    /// Whether block `at` lays a page of rows at a time; it then tells its size.
    fn paged(&self, _at: usize) -> bool {
        false
    }
    /// Block `at`'s rows in `range`.
    fn page(&self, at: usize, range: std::ops::Range<usize>) -> Vec<Row<'_>> {
        let rows = self.lines(at).into_iter().skip(range.start);
        rows.take(range.len()).collect()
    }
    /// The source lines block `at` lays one at a time, when it lays them so; it then tells its size.
    fn lined(&self, _at: usize) -> Option<lined::Lined> {
        None
    }
    /// The line row `row` of lined block `at` shows, and the line's row it is.
    fn line_at(&self, _at: usize, row: usize) -> (u64, usize) {
        (row as u64, 0)
    }
    /// Every row of line `id` of lined block `at`.
    fn line_rows(&self, _at: usize, _id: u64) -> counted::Laid {
        counted::Laid::from([])
    }
    /// The first row of line `id` of lined block `at`, while the block holds it.
    fn line_row(&self, _at: usize, id: u64) -> Option<usize> {
        usize::try_from(id).ok()
    }
    /// Block `at`'s items, when it lays them one at a time; else the block is one item.
    fn items(&self, _at: usize) -> Option<Vec<Item>> {
        None
    }
    /// The rows of item `item` of block `at`.
    fn item(&self, at: usize, item: usize) -> Vec<Row<'_>> {
        let mut items = self.itemed(at).into_iter();
        items.nth(item).map(|(_, rows)| rows).unwrap_or_default()
    }
    /// How many rows item `item` of block `at` lays, when it knows without laying them.
    fn item_size(&self, _at: usize, _item: usize) -> Option<usize> {
        None
    }
    /// Block `at`'s rows split into items by what each stands for, when it lays them together.
    fn itemed(&self, at: usize) -> Itemed<'_> {
        whole(self.lines(at))
    }
}

/// The blocks, where each one's rows start, and the rows they laid.
pub(crate) struct Grid<B> {
    pub blocks: B,
    counts: Rc<Counts>,
    /// The first rows, which stay at the top while the rest scroll.
    pub pinned: usize,
}

impl<B: Blocks> Grid<B> {
    /// The grid laid out with nothing kept.
    #[cfg(test)]
    pub(crate) fn new(blocks: B) -> Self {
        let counts = Rc::new(counted::count(&blocks, 0, None));
        Self::of(blocks, counts)
    }

    /// The grid at `cols`, its rows kept in `counted` while their revision holds.
    pub(crate) fn kept(blocks: B, counted: &Counted, cols: usize) -> Self {
        let counts = counted.of(&blocks, cols);
        Self::of(blocks, counts)
    }

    fn of(blocks: B, counts: Rc<Counts>) -> Self {
        let grid = Self {
            blocks,
            counts,
            pinned: 0,
        };
        #[cfg(test)]
        sound::sound(&grid);
        grid
    }

    pub(crate) fn pinning(self, pinned: usize) -> Self {
        Self { pinned, ..self }
    }

    pub(crate) fn len(&self) -> usize {
        self.counts.starts.last().copied().unwrap_or_default()
    }

    /// The row `held` names, kept inside its block.
    pub(crate) fn row_of(&self, (block, row): Held) -> Option<usize> {
        let starts = &self.counts.starts;
        let start = *starts.get(block).filter(|_| block + 1 < starts.len())?;
        let end = starts[block + 1];
        (end > start).then(|| (start + row).min(end - 1))
    }

    pub(crate) fn held(&self, row: usize) -> Option<Held> {
        let block = self.block_of(row)?;
        Some((block, row - self.counts.starts[block]))
    }

    fn block_of(&self, row: usize) -> Option<usize> {
        let starts = &self.counts.starts;
        (row < self.len()).then(|| starts.partition_point(|one| *one <= row) - 1)
    }

    fn block(&self, at: usize) -> &[Row<'static>] {
        self.counts.laid(at, || self.blocks.lines(at))
    }

    /// Row `row` of block `at`.
    fn row_in(&self, at: usize, row: usize) -> Option<&Row<'static>> {
        if let Some(items) = self.counts.items(at) {
            let (no, inside) = items.at(row);
            return items.rows(no, || self.blocks.item(at, no)).get(inside);
        }
        if let Some(lines) = self.counts.lined(at) {
            let (id, part) = self.blocks.line_at(at, row);
            return lines.line(id, || self.blocks.line_rows(at, id)).get(part);
        }
        match self.counts.paged(at) {
            true => self
                .counts
                .paged_row((at, row), |range| self.blocks.page(at, range)),
            false => self.block(at).get(row),
        }
    }

    /// The first row of every block `{` `}` stop on.
    pub(crate) fn heads(&self) -> Vec<usize> {
        let count = self.counts.keys.len();
        let heads = (0..count).filter(|at| self.blocks.heads(*at));
        heads.map(|at| self.counts.starts[at]).collect()
    }

    /// Row `row`, and the block it stands in.
    pub(crate) fn line(&self, row: usize) -> Option<(&Row<'static>, usize)> {
        let block = self.block_of(row)?;
        let at = row - self.counts.starts[block];
        Some((self.row_in(block, at)?, block))
    }

    /// The rows in `range`, each beside its row.
    pub(crate) fn rows(&self, range: std::ops::Range<usize>) -> Vec<(usize, &Row<'static>)> {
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
    pub(crate) fn stuck(&self, sight: Sight, scroll: f32) -> Option<usize> {
        let top = sight.seen(scroll).start;
        let fold = self.line(top)?.0.fold.as_ref().filter(|one| !one.head)?;
        let head = self.head_of(top, &fold.target)?;
        (head < top && head >= self.pinned).then_some(head)
    }

    /// The scroll nearest `scroll` that keeps row `row` out from under a stuck head.
    pub(crate) fn clear(&self, sight: Sight, (row, scroll): (usize, f32)) -> f32 {
        let under = sight.y(row, scroll) - sight.head() - sight.line;
        match self.stuck(sight, scroll) {
            Some(head) if head != row && under < 0.0 => (scroll - under).min(sight.extent()),
            _ => scroll,
        }
    }

    /// The head of the fold `target`, at row `row` or the nearest over it.
    pub(crate) fn head_of(&self, row: usize, target: &crate::hit::Target) -> Option<usize> {
        let heads = |one: &Row| {
            one.fold
                .as_ref()
                .is_some_and(|f| f.head && f.target == *target)
        };
        let mut block = self.block_of(row)?;
        loop {
            if self.counts.paged(block) || self.counts.lined(block).is_some() {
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
