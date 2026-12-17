//! Rows on a character grid, laid out a block at a time: every row one line high, every
//! character one cell wide. A view builds its rows; the pane draws, walks and copies them.

mod column;
pub(crate) mod columned;
mod counted;
mod out;
mod paint;
mod pane;
pub(crate) mod prose;
pub(crate) mod row;
pub(crate) mod rule;
mod said;
mod sight;
mod walk;

pub(crate) use column::{here, tabled};
pub(crate) use counted::{Counted, Counts, Starts};
pub(crate) use out::Out;
pub(crate) use paint::paint;
pub(crate) use pane::{Pane, Place, drawn, kept, scrolled};
pub(crate) use row::{Face, Fold, Ground, Row, RowKey, Span};
pub(crate) use said::Said;
pub(crate) use sight::Sight;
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
    type Line;
    fn count(&self) -> usize;
    /// Block `at`'s rows, the blank that closes it included.
    fn lines(&self, at: usize) -> Vec<Self::Line>;
    /// How many rows block `at` lays out.
    fn size(&self, at: usize) -> usize {
        self.lines(at).len()
    }
    /// Whether `{` `}` stop on block `at`.
    fn heads(&self, _at: usize) -> bool {
        true
    }
    /// What block `at` stands for, kept while the blocks around it come and go.
    fn key(&self, at: usize) -> u64 {
        at as u64
    }
}

/// The blocks, and where each one's rows start, then the row past the last.
pub(crate) struct Grid<B> {
    pub blocks: B,
    starts: Starts,
    /// The first rows, which stay at the top while the rest scroll.
    pub pinned: usize,
}

/// Where each block's rows start, then the row past the last; and each block's key.
pub(crate) fn count<B: Blocks>(blocks: &B) -> Counts {
    let mut starts = Vec::with_capacity(blocks.count() + 1);
    let mut keys = Vec::with_capacity(blocks.count());
    let mut at = 0;
    for block in 0..blocks.count() {
        starts.push(at);
        keys.push(blocks.key(block));
        at += blocks.size(block);
    }
    starts.push(at);
    Counts { starts, keys }
}

impl<B: Blocks> Grid<B> {
    pub(crate) fn new(blocks: B, starts: Starts) -> Self {
        Self {
            blocks,
            starts,
            pinned: 0,
        }
    }

    pub(crate) fn pinning(self, pinned: usize) -> Self {
        Self { pinned, ..self }
    }

    pub(crate) fn len(&self) -> usize {
        self.starts.starts.last().copied().unwrap_or_default()
    }

    /// The row `key` names, or the last of its block when the block grew shorter.
    pub(crate) fn find(&self, (block, row): RowKey) -> Option<usize> {
        let at = self.starts.keys.iter().position(|one| *one == block)?;
        self.row_of((at, row))
    }

    /// The key of row `row`.
    pub(crate) fn key_at(&self, row: usize) -> Option<RowKey> {
        let (block, at) = self.held(row)?;
        Some((*self.starts.keys.get(block)?, at))
    }

    /// The row `held` names, kept inside its block.
    pub(crate) fn row_of(&self, (block, row): Held) -> Option<usize> {
        let start = *self
            .starts
            .starts
            .get(block)
            .filter(|_| block < self.blocks.count())?;
        let end = self.starts.starts[block + 1];
        (end > start).then(|| (start + row).min(end - 1))
    }

    pub(crate) fn held(&self, row: usize) -> Option<Held> {
        let block = self.block_of(row)?;
        Some((block, row - self.starts.starts[block]))
    }

    fn block_of(&self, row: usize) -> Option<usize> {
        (row < self.len()).then(|| self.starts.starts.partition_point(|one| *one <= row) - 1)
    }

    /// The first row of every block `{` `}` stop on.
    pub(crate) fn heads(&self) -> Vec<usize> {
        let count = self.blocks.count();
        let heads = (0..count).filter(|at| self.blocks.heads(*at));
        heads.map(|at| self.starts.starts[at]).collect()
    }

    /// Row `row`, and the block it stands in.
    pub(crate) fn line(&self, row: usize) -> Option<(B::Line, usize)> {
        let block = self.block_of(row)?;
        let mut rows = self.blocks.lines(block);
        let at = row - self.starts.starts[block];
        (at < rows.len()).then(|| (rows.swap_remove(at), block))
    }

    /// The rows in `range`, each beside its row, laid out one block at a time.
    pub(crate) fn rows(&self, range: std::ops::Range<usize>) -> Vec<(usize, B::Line)> {
        let mut out = Vec::new();
        let Some(mut block) = self.block_of(range.start) else {
            return out;
        };
        while block < self.blocks.count() && self.starts.starts[block] < range.end {
            let start = self.starts.starts[block];
            let rows = self.blocks.lines(block).into_iter().enumerate();
            let shown = rows.map(|(at, one)| (start + at, one));
            out.extend(shown.filter(|(at, _)| range.contains(at)));
            block += 1;
        }
        out
    }
}
