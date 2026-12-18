//! Each line of the open buffer as its row draws it, kept under the line's id.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;

use groove_controllers::workspace_service::{Document, shown};
use groove_types::{Highlight, spans_within};

use crate::views::grid::Row;
use crate::views::grid::counted::Laid;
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

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Shown {
    kept: RefCell<HashMap<u64, Line>>,
    /// Each line's rows on the grid by its id, and the cells a row held when they were laid.
    rows: RefCell<(usize, HashMap<u64, Laid>)>,
}

impl Shown {
    /// Lines `window` of `doc`, each laid again only once its id is new.
    pub(crate) fn of(&self, doc: &Document, window: Range<usize>) -> Vec<Line> {
        let ids: Vec<Option<u64>> = window.clone().map(|at| doc.line_id(at)).collect();
        let mut kept = self.kept.borrow_mut();
        if kept.len() > CAP {
            let seen: HashSet<u64> = ids.iter().flatten().copied().collect();
            kept.retain(|id, _| seen.contains(id));
        }
        let missing = |at: &usize| ids[at - window.start].is_some_and(|id| !kept.contains_key(&id));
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
        let line = |id: &Option<u64>| id.and_then(|id| kept.get(&id).cloned());
        ids.iter().map(|id| line(id).unwrap_or_else(none)).collect()
    }
}

impl Shown {
    /// Line `at` of `doc` as rows of the grid, `cols` cells a row, laid again only once its id is new.
    pub(crate) fn rows(&self, doc: &Document, at: usize, cols: usize) -> Laid {
        let Some(id) = doc.line_id(at) else {
            return Laid::from([]);
        };
        let mut rows = self.rows.borrow_mut();
        if rows.0 != cols {
            *rows = (cols, HashMap::new());
        }
        if let Some(laid) = rows.1.get(&id) {
            return laid.clone();
        }
        if rows.1.len() > CAP {
            let kept = self.kept.borrow();
            rows.1.retain(|id, _| kept.contains_key(id));
        }
        let line = self.of(doc, at..at + 1).pop().unwrap_or_default();
        #[cfg(test)]
        BUILT.with(|one| one.set(one.get() + 1));
        let laid: Laid = pieces(&line, cols).into();
        rows.1.insert(id, laid.clone());
        laid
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
    (ids, kept): (&[Option<u64>], &mut HashMap<u64, Line>),
) {
    let colours = doc.colours(lines.clone());
    let width = doc.indent().width();
    for (at, id) in lines.zip(ids) {
        let Some(id) = id.filter(|id| !kept.contains_key(id)) else {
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
        kept.insert(id, Rc::new(line));
    }
}

#[cfg(test)]
thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines were built as rows of the grid on this thread so far.
#[cfg(test)]
pub(crate) fn built_rows() -> usize {
    BUILT.with(std::cell::Cell::get)
}

/// How many lines were laid on this thread so far.
#[cfg(test)]
pub(crate) fn laid_lines() -> usize {
    LAID.with(std::cell::Cell::get)
}
