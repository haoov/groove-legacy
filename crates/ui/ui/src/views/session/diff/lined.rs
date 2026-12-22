//! The file view's text on rows of the grid: each line an item, laid once under its id and stamp.

use groove_controllers::workspace_service::Buffer;

use super::shown::Shown;
use super::wrapping::{Starts, UNWRAPPED, line_of};
use crate::grid::{Blocks, Item, Row, key_of};

/// The open buffer's lines, each laid once under its id and cut where it wraps.
pub(crate) struct FileLines<'a> {
    buffer: &'a Buffer,
    shown: &'a Shown,
    key: u64,
    wrap: Option<(Starts, usize)>,
}

impl<'a> FileLines<'a> {
    pub(crate) fn new(
        buffer: &'a Buffer,
        shown: &'a Shown,
        key: u64,
        wrap: Option<(Starts, usize)>,
    ) -> Self {
        Self {
            buffer,
            shown,
            key,
            wrap,
        }
    }

    fn rows(&self) -> usize {
        match &self.wrap {
            Some((starts, _)) => starts.last().copied().unwrap_or_default(),
            None => self.buffer.lines(),
        }
    }

    /// The cells a row holds: the wrap's width, or every line on one row.
    fn cols(&self) -> usize {
        self.wrap.as_ref().map_or(UNWRAPPED, |(_, cols)| *cols)
    }
}

impl Blocks for FileLines<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        1
    }

    fn key(&self, _at: usize) -> u64 {
        self.key
    }

    fn revision(&self) -> u64 {
        let painted = self.buffer.painted();
        key_of((
            self.key,
            painted,
            self.buffer.lines(),
            self.cols(),
            self.rows(),
        ))
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(self.rows())
    }

    fn heads(&self, _at: usize) -> bool {
        false
    }

    fn items(&self, _at: usize) -> Option<usize> {
        Some(self.buffer.lines())
    }

    fn item(&self, _at: usize, n: usize) -> Item {
        let doc = self.buffer.document();
        let id = doc.line_id(n).unwrap_or(u64::MAX - n as u64);
        let width = doc.indent().width();
        Item::new(id, key_of((doc.line_stamp(n), width)))
    }

    fn item_rows(&self, _at: usize, n: usize) -> Vec<Row<'_>> {
        #[cfg(test)]
        if !crate::grid::sound::checking() {
            BUILT.with(|one| one.set(one.get() + 1));
        }
        self.shown.rows(self.buffer.document(), n, self.cols())
    }

    fn keeps_starts(&self, _at: usize) -> bool {
        true
    }

    fn item_at(&self, _at: usize, row: usize) -> Option<(usize, usize)> {
        Some(match &self.wrap {
            Some((starts, _)) => line_of(starts, row),
            None => (row, 0),
        })
    }

    fn item_start(&self, _at: usize, n: usize) -> Option<usize> {
        match &self.wrap {
            Some((starts, _)) => starts.get(n).copied(),
            None => (n < self.buffer.lines()).then_some(n),
        }
    }

    fn item_of(&self, _at: usize, id: u64) -> Option<usize> {
        self.buffer.document().line_of(id)
    }
}

#[cfg(test)]
thread_local! {
    static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines were built as rows of the grid on this thread so far.
#[cfg(test)]
pub(crate) fn built_rows() -> usize {
    BUILT.with(std::cell::Cell::get)
}
