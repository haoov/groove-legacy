//! Rows on a character grid, laid out a block at a time: every row one line high, every
//! character one cell wide. The conversation, FORGE and OVERVIEW stand on it.

mod column;
mod counted;
pub(crate) mod rule;
mod said;
mod sight;
mod walk;

pub(crate) use column::{Kept, column, shown};
pub(crate) use counted::{Counted, Starts};
pub(crate) use said::{Rows, Said};
pub(crate) use sight::Sight;
pub(crate) use walk::walked;

/// A row held: its block, and its row in the block.
pub type Held = (usize, usize);

/// What a grid is made of: blocks, each laying out its own rows.
pub(crate) trait Blocks {
    type Line;
    fn count(&self) -> usize;
    /// Block `at`'s rows, the blank that closes it included.
    fn lines(&self, at: usize) -> Vec<Self::Line>;
    /// Whether `{` `}` stop on block `at`.
    fn heads(&self, _at: usize) -> bool {
        true
    }
}

/// The blocks, and where each one's rows start, then the row past the last.
pub(crate) struct Grid<B> {
    pub blocks: B,
    starts: Starts,
}

/// Where each block's rows start, then the row past the last.
pub(crate) fn count<B: Blocks>(blocks: &B) -> Vec<usize> {
    let mut starts = Vec::with_capacity(blocks.count() + 1);
    let mut at = 0;
    for block in 0..blocks.count() {
        starts.push(at);
        at += blocks.lines(block).len();
    }
    starts.push(at);
    starts
}

impl<B: Blocks> Grid<B> {
    pub(crate) fn new(blocks: B, starts: Starts) -> Self {
        Self { blocks, starts }
    }

    pub(crate) fn len(&self) -> usize {
        self.starts.last().copied().unwrap_or_default()
    }

    /// The row `held` names, kept inside its block.
    pub(crate) fn row_of(&self, (block, row): Held) -> Option<usize> {
        let start = *self
            .starts
            .get(block)
            .filter(|_| block < self.blocks.count())?;
        let end = self.starts[block + 1];
        (end > start).then(|| (start + row).min(end - 1))
    }

    pub(crate) fn held(&self, row: usize) -> Option<Held> {
        let block = self.block_of(row)?;
        Some((block, row - self.starts[block]))
    }

    fn block_of(&self, row: usize) -> Option<usize> {
        (row < self.len()).then(|| self.starts.partition_point(|one| *one <= row) - 1)
    }

    /// The first row of every block `{` `}` stop on.
    pub(crate) fn heads(&self) -> Vec<usize> {
        let count = self.blocks.count();
        let heads = (0..count).filter(|at| self.blocks.heads(*at));
        heads.map(|at| self.starts[at]).collect()
    }

    /// Row `row`, and the block it stands in.
    pub(crate) fn line(&self, row: usize) -> Option<(B::Line, usize)> {
        let block = self.block_of(row)?;
        let mut rows = self.blocks.lines(block);
        let at = row - self.starts[block];
        (at < rows.len()).then(|| (rows.swap_remove(at), block))
    }

    /// The rows in `range`, each beside its row, laid out one block at a time.
    pub(crate) fn rows(&self, range: std::ops::Range<usize>) -> Vec<(usize, B::Line)> {
        let mut out = Vec::new();
        let Some(mut block) = self.block_of(range.start) else {
            return out;
        };
        while block < self.blocks.count() && self.starts[block] < range.end {
            let start = self.starts[block];
            let rows = self.blocks.lines(block).into_iter().enumerate();
            let shown = rows.map(|(at, one)| (start + at, one));
            out.extend(shown.filter(|(at, _)| range.contains(at)));
            block += 1;
        }
        out
    }
}
