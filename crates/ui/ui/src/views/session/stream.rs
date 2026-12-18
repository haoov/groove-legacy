//! A read-only log on rows of the grid: rows pinned over it, then its lines, each laid once.

pub(crate) mod job;
pub(crate) mod levels;
pub(crate) mod marks;
pub(crate) mod pane;
mod pod;

use groove_controllers::workspace_service::{Buffer, shown};
use groove_types::{Highlight, spans_within};
use groove_ui_kit::base::style::Role;

use super::diff::wrapping::{Starts, line_of};
use crate::grid::counted::Laid;
use crate::grid::lined::Lined;
use crate::grid::{Blocks, Row, Span, key_of};

pub(crate) use pane::{JobPane, LogPane};

/// The key of the rows pinned over the lines.
pub(crate) const HEAD: u64 = 0x5354_5245;

/// Whether the row held stands on the rows pinned over the log.
pub(crate) fn banded(held: Option<crate::grid::RowKey>) -> bool {
    held.is_some_and(|(block, _, _)| block == HEAD)
}
const SAID: u64 = 0x5341_4944;

/// A log's lines: its buffer, the id of its first line, its colours, its wrap.
pub(crate) struct Log<'a> {
    pub buffer: &'a Buffer,
    /// What names this text: its lines' rows are kept under it.
    pub key: u64,
    /// The id of the buffer's first line, counted from the stream's first.
    pub first: u64,
    /// Whether a container's name follows each clock.
    pub tagged: bool,
    /// Where each line's rows start, and the cells a row holds, while lines wrap.
    pub wrap: Option<(Starts, usize)>,
}

/// The rows pinned over a log, then its lines, or why it shows none.
pub(crate) struct Stream<'a> {
    pub head: Vec<Row<'static>>,
    pub log: Option<Log<'a>>,
    pub said: Option<Row<'static>>,
    pub revision: u64,
}

impl Stream<'_> {
    fn part(&self, at: usize) -> Part<'_> {
        match (at, &self.log) {
            (0, _) => Part::Head,
            (1, Some(log)) => Part::Lines(log),
            _ => Part::Said,
        }
    }
}

enum Part<'a> {
    Head,
    Lines(&'a Log<'a>),
    Said,
}

impl Log<'_> {
    /// How many lines stand under the rows in sight, scrolled `scroll` with rows `line` tall.
    pub(super) fn below(&self, scroll: f32, (line, rows): (f32, usize)) -> usize {
        let first = (scroll / line.max(1.0)).floor().max(0.0) as usize;
        let end = first.saturating_add(rows).min(self.rows());
        let seen = match &self.wrap {
            Some((starts, _)) if end < self.rows() => line_of(starts, end).0,
            _ => end,
        };
        self.buffer.lines().saturating_sub(seen)
    }

    fn rows(&self) -> usize {
        match &self.wrap {
            Some((starts, _)) => starts.last().copied().unwrap_or_default(),
            None => self.buffer.lines(),
        }
    }

    /// Line `id`'s rows: its text after its tabs, coloured by its level, cut where it wraps.
    fn laid(&self, id: u64) -> Vec<Row<'static>> {
        let line = id.saturating_sub(self.first) as usize;
        let text = self.buffer.line(line).unwrap_or_default();
        let width = self.buffer.document().indent().width();
        let (text, spans) = shown(&text, &levels::spans(&text, self.tagged), width);
        let cols = self
            .wrap
            .as_ref()
            .map_or(usize::MAX, |(_, cols)| (*cols).max(1));
        crate::components::cells::rows_of(&text, cols)
            .map(|(range, lead)| led(lead, &text[range.clone()], &spans_within(&spans, range)))
            .collect()
    }
}

/// `text` as spans after `lead` blank cells.
pub(crate) fn led(lead: usize, text: &str, spans: &[Highlight]) -> Row<'static> {
    let row = coloured(text, spans);
    if lead == 0 {
        return row;
    }
    let mut out = Row::blank();
    out.push(Span::thin(" ".repeat(lead), Role::Text));
    out.spans.extend(row.spans);
    out
}

/// `text` as spans: each coloured run in its colour, the rest as plain text.
pub(crate) fn coloured(text: &str, spans: &[Highlight]) -> Row<'static> {
    let mut row = Row::blank();
    let mut at = 0;
    for one in spans {
        if one.range.start > at {
            row.push(Span::thin(
                text[at..one.range.start].to_string(),
                Role::Text,
            ));
        }
        row.push(Span::captured(
            text[one.range.clone()].to_string(),
            one.capture,
        ));
        at = one.range.end;
    }
    if at < text.len() || row.spans.is_empty() {
        row.push(Span::thin(text[at..].to_string(), Role::Text));
    }
    row
}

impl Blocks for Stream<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        1 + usize::from(self.log.is_some()) + usize::from(self.said.is_some())
    }

    fn key(&self, at: usize) -> u64 {
        match self.part(at) {
            Part::Head => HEAD,
            Part::Lines(log) => log.key,
            Part::Said => SAID,
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(match self.part(at) {
            Part::Head => self.head.len(),
            Part::Lines(log) => log.rows(),
            Part::Said => 1,
        })
    }

    fn heads(&self, at: usize) -> bool {
        !matches!(self.part(at), Part::Lines(_))
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        match self.part(at) {
            Part::Head => self.head.clone(),
            Part::Lines(_) => Vec::new(),
            Part::Said => self.said.clone().into_iter().collect(),
        }
    }

    fn lined(&self, at: usize) -> Option<Lined> {
        let Part::Lines(log) = self.part(at) else {
            return None;
        };
        Some(Lined {
            first: log.first,
            count: log.buffer.lines(),
            open: None,
            carry: true,
        })
    }

    fn line_at(&self, at: usize, row: usize) -> (u64, usize) {
        let Part::Lines(log) = self.part(at) else {
            return (0, 0);
        };
        let (line, part) = match &log.wrap {
            Some((starts, _)) => line_of(starts, row),
            None => (row, 0),
        };
        (log.first + line as u64, part)
    }

    fn line_row(&self, at: usize, id: u64) -> Option<usize> {
        let Part::Lines(log) = self.part(at) else {
            return None;
        };
        let line = usize::try_from(id.checked_sub(log.first)?).ok()?;
        match &log.wrap {
            Some((starts, _)) => starts.get(line).copied(),
            None => (line < log.buffer.lines()).then_some(line),
        }
    }

    fn line_rows(&self, at: usize, id: u64) -> Laid {
        match self.part(at) {
            Part::Lines(log) => log.laid(id).into(),
            _ => Laid::from([]),
        }
    }
}

/// The revision of a stream's rows: its head's, its text's, and its wrap.
pub(crate) fn revision(head: u64, log: Option<&Log>) -> u64 {
    let read = log.map(|one| {
        (
            one.key,
            one.first,
            one.buffer.lines(),
            one.wrap.as_ref().map(|w| w.1),
        )
    });
    key_of((head, read))
}
