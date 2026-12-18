//! A block laid one source line at a time: each line's rows kept under its id while it holds.

use std::cell::OnceCell;
use std::rc::Rc;

use super::counted::Laid;
use super::row::Row;

/// How many lines one piece of the kept rows covers.
pub const CHUNK: u64 = 256;

/// A lined block's lines: the id of its first, how many, and the one line that may still change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lined {
    pub first: u64,
    pub count: usize,
    /// The id and stamp of the line still written to, laid again once its stamp moves.
    pub open: Option<(u64, u64)>,
    /// Whether a line keeps its id from one revision to the next; else nothing laid is kept.
    pub carry: bool,
}

type Chunk<T> = Rc<[OnceCell<Laid<T>>]>;

/// The rows each line laid, by its id, a chunk of lines at a time.
#[derive(Debug)]
pub struct Lines<T> {
    pub lined: Lined,
    chunks: Box<[OnceCell<Chunk<T>>]>,
}

impl<T> Lines<T> {
    /// The lines of `lined`, keeping from `was` every line laid that still holds.
    pub fn of(lined: Lined, was: Option<&Lines<T>>) -> Self {
        let span = chunks(lined);
        let kept = |no: u64| {
            let was = was.filter(|_| lined.carry)?;
            let chunk = was.chunk(no)?;
            Some(
                match was.lined.open.filter(|one| Some(*one) != lined.open) {
                    Some((id, _)) if id / CHUNK == no => without(chunk, id),
                    _ => chunk.clone(),
                },
            )
        };
        let chunks = span
            .map(|no| kept(no).map_or_else(OnceCell::new, OnceCell::from))
            .collect();
        Self { lined, chunks }
    }

    fn chunk(&self, no: u64) -> Option<&Chunk<T>> {
        let at = no.checked_sub(self.lined.first / CHUNK)?;
        self.chunks.get(at as usize)?.get()
    }

    /// Line `id`'s rows, laid by `lay` the first time they are asked for.
    pub fn line(&self, id: u64, lay: impl FnOnce() -> Laid<T>) -> &[Row<'static, T>] {
        let Some(at) = id.checked_sub(self.lined.first / CHUNK * CHUNK) else {
            return &[];
        };
        let Some(chunk) = self.chunks.get((at / CHUNK) as usize) else {
            return &[];
        };
        let chunk = chunk.get_or_init(|| (0..CHUNK).map(|_| OnceCell::new()).collect());
        chunk[(at % CHUNK) as usize].get_or_init(|| {
            #[cfg(any(test, feature = "sound"))]
            LAID.with(|one| one.set(one.get() + 1));
            lay()
        })
    }

    /// The lines laid so far, with their rows.
    #[cfg(any(test, feature = "sound"))]
    pub fn laid(&self) -> Vec<(u64, &[Row<'static, T>])> {
        let base = self.lined.first / CHUNK * CHUNK;
        let chunks = self.chunks.iter().enumerate();
        let laid = chunks.filter_map(|(no, one)| Some((no as u64, one.get()?)));
        let lines = laid.flat_map(|(no, chunk)| {
            let cells = chunk.iter().enumerate();
            cells
                .filter_map(move |(at, one)| Some((base + no * CHUNK + at as u64, &one.get()?[..])))
        });
        lines.collect()
    }
}

/// The chunks `lined` reaches, by number.
fn chunks(lined: Lined) -> std::ops::Range<u64> {
    match lined.count {
        0 => 0..0,
        count => lined.first / CHUNK..(lined.first + count as u64 - 1) / CHUNK + 1,
    }
}

/// `chunk` with line `id`'s rows dropped, the others kept.
fn without<T>(chunk: &Chunk<T>, id: u64) -> Chunk<T> {
    let gone = (id % CHUNK) as usize;
    let cells = chunk.iter().enumerate();
    cells
        .map(|(at, one)| {
            if at == gone {
                OnceCell::new()
            } else {
                one.clone()
            }
        })
        .collect()
}

#[cfg(any(test, feature = "sound"))]
thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines were laid on this thread so far.
#[cfg(any(test, feature = "sound"))]
pub fn laid_lines() -> usize {
    LAID.with(std::cell::Cell::get)
}
