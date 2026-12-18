//! Where each block's rows start and the rows it laid, kept across frames under its stamp.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::Blocks;
use super::lined::Lines;
use super::row::Row;

/// A block's rows, laid out once for its stamp and width.
pub(crate) type Laid = Rc<[Row<'static>]>;

/// How many rows a paged block lays at once.
pub(crate) const PAGE: usize = 64;

/// A block's rows: laid whole, or a page at a time as they are asked for.
#[derive(Debug, Clone)]
enum Lay {
    Whole(OnceCell<Laid>),
    Paged(Rc<[OnceCell<Laid>]>),
    Lined(Rc<Lines>),
}

/// Where each block's rows start, then the row past the last; each block's key, stamp and rows.
#[derive(Debug)]
pub(crate) struct Counts {
    pub starts: Vec<usize>,
    pub keys: Vec<u64>,
    stamps: Vec<u64>,
    found: HashMap<u64, usize>,
    laid: Vec<Lay>,
    revision: u64,
    cols: usize,
}

impl Counts {
    pub(crate) fn find(&self, key: u64) -> Option<usize> {
        self.found.get(&key).copied()
    }

    /// Block `at`'s rows, laid out by `lay` the first time they are asked for; none when paged.
    pub(crate) fn laid<'r>(
        &self,
        at: usize,
        lay: impl FnOnce() -> Vec<Row<'r>>,
    ) -> &[Row<'static>] {
        match &self.laid[at] {
            Lay::Whole(laid) => laid.get_or_init(|| owned(lay())),
            Lay::Paged(_) | Lay::Lined(_) => &[],
        }
    }

    /// Block `at`'s lines, when it lays a line at a time.
    pub(crate) fn lined(&self, at: usize) -> Option<&Lines> {
        match &self.laid[at] {
            Lay::Lined(lines) => Some(lines),
            _ => None,
        }
    }

    pub(crate) fn paged(&self, at: usize) -> bool {
        matches!(self.laid[at], Lay::Paged(_))
    }

    /// Row `row` of paged block `at`, its page laid by `lay` the first time it is asked for.
    pub(crate) fn paged_row<'r>(
        &self,
        (at, row): (usize, usize),
        lay: impl FnOnce(std::ops::Range<usize>) -> Vec<Row<'r>>,
    ) -> Option<&Row<'static>> {
        let Lay::Paged(pages) = &self.laid[at] else {
            return None;
        };
        let size = self.starts[at + 1] - self.starts[at];
        let page = row / PAGE;
        let from = page * PAGE;
        let laid = pages
            .get(page)?
            .get_or_init(|| owned(lay(from..(from + PAGE).min(size))));
        laid.get(row - from)
    }

    /// Block `at`'s rows when laid whole, or page `page` of them when paged.
    #[cfg(test)]
    pub(crate) fn kept_rows(&self, at: usize, page: usize) -> Option<&[Row<'static>]> {
        match &self.laid[at] {
            Lay::Whole(laid) => laid.get().map(|one| &one[..]),
            Lay::Paged(pages) => pages.get(page)?.get().map(|one| &one[..]),
            Lay::Lined(_) => None,
        }
    }

    /// The rows block `key` laid, while its stamp and the width hold.
    fn kept(&self, key: u64, (stamp, cols): (u64, usize)) -> Option<Lay> {
        let at = self.find(key)?;
        let held = self.stamps[at] == stamp && self.cols == cols;
        match &self.laid[at] {
            Lay::Whole(laid) if laid.get().is_none() => None,
            lay => held.then(|| lay.clone()),
        }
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
        let size = blocks.size(block);
        let lay = match blocks.lined(block) {
            Some(lined) => Some(Lay::Lined(Rc::new(Lines::of(
                lined,
                lines_of(was, (key, cols)),
            )))),
            None => was.and_then(|one| one.kept(key, (stamp, cols))),
        };
        let lay = lay.unwrap_or_else(|| match (blocks.paged(block), size) {
            (true, Some(size)) => {
                Lay::Paged((0..size.div_ceil(PAGE)).map(|_| OnceCell::new()).collect())
            }
            _ => Lay::Whole(OnceCell::new()),
        });
        counts.starts.push(at);
        counts.keys.push(key);
        counts.stamps.push(stamp);
        counts.found.entry(key).or_insert(block);
        counts.laid.push(lay);
        at += match size {
            Some(size) => size,
            None => counts.laid(block, || blocks.lines(block)).len(),
        };
    }
    counts.starts.push(at);
    counts
}

/// The lines block `key` laid in `was`, at the same width.
fn lines_of(was: Option<&Counts>, (key, cols): (u64, usize)) -> Option<&Lines> {
    let was = was.filter(|one| one.cols == cols)?;
    was.lined(was.find(key)?)
}

fn owned(rows: Vec<Row<'_>>) -> Laid {
    rows.into_iter().map(Row::owned).collect()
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
