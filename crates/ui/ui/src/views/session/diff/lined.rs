//! The file view's text on rows of the grid: each line laid once under its id.

use groove_controllers::workspace_service::Buffer;

use super::shown::Shown;
use super::wrapping::{Starts, UNWRAPPED, line_of};
use crate::grid::counted::Laid;
use crate::grid::lined::Lined;
use crate::grid::{Blocks, Row, key_of};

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

    fn lines(&self, _at: usize) -> Vec<Row<'_>> {
        Vec::new()
    }

    fn lined(&self, _at: usize) -> Option<Lined> {
        Some(Lined {
            first: 0,
            count: self.buffer.lines(),
            open: None,
            carry: false,
        })
    }

    fn line_at(&self, _at: usize, row: usize) -> (u64, usize) {
        let (line, part) = match &self.wrap {
            Some((starts, _)) => line_of(starts, row),
            None => (row, 0),
        };
        (line as u64, part)
    }

    fn line_row(&self, _at: usize, line: u64) -> Option<usize> {
        let line = usize::try_from(line).ok()?;
        match &self.wrap {
            Some((starts, _)) => starts.get(line).copied(),
            None => (line < self.buffer.lines()).then_some(line),
        }
    }

    fn line_rows(&self, _at: usize, line: u64) -> Laid {
        let doc = self.buffer.document();
        self.shown.rows(doc, line as usize, self.cols())
    }
}
