//! Each line of the open buffer as its row draws it, kept under the line's id while its stamp holds.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use groove_controllers::workspace_service::{Document, shown};
use groove_types::{Highlight, spans_within};

use crate::grid::Row;
use crate::views::session::stream::led;

/// How many lines it keeps before it gives up those out of sight.
const CAP: usize = 4096;

/// A line's text with its tabs laid out, its colours, and the line as typed where tabs differ.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Text {
    pub(crate) text: String,
    pub(crate) spans: Vec<Highlight>,
    typed: Option<String>,
}

impl Text {
    /// The line as the buffer holds it, which columns are counted over.
    pub(crate) fn typed(&self) -> &str {
        self.typed.as_deref().unwrap_or(&self.text)
    }
}

pub(crate) type Line = Rc<Text>;

/// A line's id and its stamp.
type Read = Option<(u64, u64)>;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Shown {
    kept: RefCell<HashMap<u64, (u64, Line)>>,
}

/// Whether `kept` holds `read` at its stamp.
fn holds(kept: &HashMap<u64, (u64, Line)>, read: Read) -> bool {
    read.is_some_and(|(id, stamp)| kept.get(&id).is_some_and(|one| one.0 == stamp))
}

impl Shown {
    /// Lines `window` of `doc`, each laid again only once its stamp moved.
    pub(crate) fn of(&self, doc: &Document, window: Range<usize>) -> Vec<Line> {
        let read = |at: usize| Some((doc.line_id(at)?, doc.line_stamp(at)?));
        let ids: Vec<Read> = window.clone().map(read).collect();
        let mut kept = self.kept.borrow_mut();
        if kept.len() > CAP {
            let seen: HashSet<u64> = ids.iter().flatten().map(|one| one.0).collect();
            kept.retain(|id, _| seen.contains(id));
        }
        let missing =
            |at: &usize| ids[at - window.start].is_some() && !holds(&kept, ids[at - window.start]);
        let first = window.clone().find(missing);
        let last = window.clone().rev().find(missing);
        if let (Some(first), Some(last)) = (first, last) {
            laid(
                doc,
                first..last + 1,
                (&ids[first - window.start..], &mut kept),
            );
        }
        let none = || Rc::new(Text::default());
        let line = |read: &Read| read.and_then(|(id, _)| Some(kept.get(&id)?.1.clone()));
        ids.iter().map(|id| line(id).unwrap_or_else(none)).collect()
    }

    /// Line `at` of `doc` as rows of the grid, `cols` cells a row.
    pub(crate) fn rows(&self, doc: &Document, at: usize, cols: usize) -> Vec<Row<'static>> {
        let line = self.of(doc, at..at + 1).pop().unwrap_or_default();
        pieces(&line, cols)
    }
}

/// A line's rows, `cols` cells each, every coloured run in its colour.
fn pieces(line: &Line, cols: usize) -> Vec<Row<'static>> {
    let (text, spans) = (&line.text, &line.spans);
    crate::components::cells::rows_of(text, cols)
        .map(|(range, lead)| led(lead, &text[range.clone()], &spans_within(spans, range)))
        .collect()
}

/// Lays `lines` of `doc` not kept yet, their colours read in one pass.
fn laid(
    doc: &Document,
    lines: Range<usize>,
    (ids, kept): (&[Read], &mut HashMap<u64, (u64, Line)>),
) {
    let colours = doc.colours(lines.clone());
    let width = doc.indent().width();
    for (at, id) in lines.zip(ids) {
        let Some((id, stamp)) = id.filter(|_| !holds(kept, *id)) else {
            continue;
        };
        let text = doc.line(at).unwrap_or_default();
        #[cfg(test)]
        LAID.with(|one| one.set(one.get() + 1));
        let (text_, spans) = shown(&text, colours.of(at), width);
        let typed = (text_ != text).then(|| text.into_owned());
        let line = Text {
            text: text_,
            spans,
            typed,
        };
        kept.insert(id, (stamp, Rc::new(line)));
    }
}

#[cfg(test)]
thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines were laid on this thread so far.
#[cfg(test)]
pub(crate) fn laid_lines() -> usize {
    LAID.with(std::cell::Cell::get)
}
