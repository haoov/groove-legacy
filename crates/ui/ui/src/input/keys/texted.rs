//! NORMAL and VISUAL on a text buffer, the code's and every line's: what a key does to its selection.
//!
//! The head stands on the cursor's letter and the selection holds it; a backward selection's anchor stands past its first letter.

use groove_controllers::workspace_service::Buffer;
use groove_types::{Caret, Edit, Motion, Selection};
use groove_ui_kit::grid::motion;

use crate::keymap::{Normal, Piece, Spot};

mod moves;
mod pairs;
mod verbs;

pub(super) use moves::letters;

/// What a key does to a buffer; `Put` reads the clipboard in after its caret move.
pub(super) enum Texted {
    Edits(Vec<Edit>),
    Copy(String),
    Type(Vec<Edit>),
    Cut {
        copy: Option<String>,
        edits: Vec<Edit>,
        typing: bool,
    },
    Put(Vec<Edit>),
}

/// What `act` does on `buffer` `times` over, in VISUAL by rows or by cells, else in NORMAL.
pub(super) fn acted(
    act: Normal,
    buffer: &Buffer,
    (visual, times): (Option<bool>, usize),
) -> Option<Texted> {
    let one = *buffer.selections().first()?;
    let head = one.head;
    if crate::keymap::edits(act) {
        let rows = visual == Some(true);
        return verbs::acted(act, buffer, (anchored(one), head), (rows, times));
    }
    match act {
        Normal::Object(inner, Piece::Pair(open)) => {
            let picked = pairs::picked(buffer, head, (open, inner));
            let edits = picked.map_or_else(Vec::new, |one| chosen(buffer, one, false));
            return Some(Texted::Edits(edits));
        }
        Normal::Copy => {
            let rows = visual == Some(true);
            return Some(Texted::Copy(copied(buffer, (anchored(one), head), rows)));
        }
        Normal::Append(spot) => return Some(Texted::Type(vec![appended(buffer, head, spot)])),
        Normal::Collapse => return Some(Texted::Edits(vec![Edit::Move(Motion::To(head))])),
        _ => {}
    }
    let to = match (visual, act) {
        (Some(_), Normal::Visual(_)) => head,
        (Some(_), _) => target(act, buffer, head, times)?,
        (None, _) => return normal(act, buffer, head, times),
    };
    let rows = visual == Some(true);
    Some(Texted::Edits(chosen(buffer, (anchored(one), to), rows)))
}

/// `j k gg G` by the buffer's lines, as a line of several lines takes them.
pub(super) fn vertical(
    act: Normal,
    buffer: &Buffer,
    (visual, times): (Option<bool>, usize),
) -> Option<Texted> {
    let one = *buffer.selections().first()?;
    let last = buffer.lines().saturating_sub(1);
    let line = match act {
        Normal::Down => (one.head.line + times).min(last),
        Normal::Up => one.head.line.saturating_sub(times),
        Normal::Top => 0,
        Normal::Bottom => last,
        _ => return None,
    };
    let column = one
        .head
        .column
        .min(letters(buffer, line).len().saturating_sub(1));
    let to = Caret::new(line, column);
    Some(Texted::Edits(match visual {
        Some(rows) => chosen(buffer, (anchored(one), to), rows),
        None => vec![Edit::Move(Motion::To(to))],
    }))
}

/// What NORMAL's `^ f t F T w e b` select from `head`.
fn normal(act: Normal, buffer: &Buffer, head: Caret, times: usize) -> Option<Texted> {
    let here = letters(buffer, head.line);
    let (from, to) = match act {
        Normal::FirstLetter => {
            let to = Caret::new(head.line, motion::first_letter(&here));
            return Some(Texted::Edits(vec![Edit::Move(Motion::To(to))]));
        }
        Normal::Sought(seek, letter) => {
            let to = moves::sought(&here, head.column, (seek, letter), times);
            (head, Caret::new(head.line, to?))
        }
        Normal::Word(word) => {
            let (line, anchor, at) = moves::words(buffer, head, word, times)?;
            (Caret::new(line, anchor), Caret::new(line, at))
        }
        _ => return None,
    };
    Some(Texted::Edits(chosen(buffer, (from, to), false)))
}

/// Where a VISUAL motion takes the head along its line, or by words across lines.
fn target(act: Normal, buffer: &Buffer, head: Caret, times: usize) -> Option<Caret> {
    let here = letters(buffer, head.line);
    let last = here.len().saturating_sub(1);
    let on = |column| Some(Caret { column, ..head });
    match act {
        Normal::Left => on(head.column.saturating_sub(times)),
        Normal::Right => on((head.column + times).min(last)),
        Normal::LineStart => on(0),
        Normal::LineEnd => on(last),
        Normal::FirstLetter => on(motion::first_letter(&here)),
        Normal::Sought(seek, letter) => {
            on(moves::sought(&here, head.column, (seek, letter), times)?)
        }
        Normal::Word(word) => {
            let (line, _, at) = moves::words(buffer, head, word, times)?;
            Some(Caret::new(line, at))
        }
        _ => None,
    }
}

/// The caret one letter back as INSERT ends, as vim's esc does; `None` at the line's start.
pub(super) fn settled(buffer: &Buffer) -> Option<Edit> {
    let caret = buffer.caret();
    let column = caret.column.checked_sub(1)?;
    Some(Edit::Move(Motion::To(Caret { column, ..caret })))
}

/// The cell the selection started on: a backward selection's anchor stands past it.
pub(super) fn anchored(one: Selection) -> Caret {
    let (anchor, head) = (one.anchor, one.head);
    match (anchor.line, anchor.column) <= (head.line, head.column) {
        true => anchor,
        false => Caret {
            column: anchor.column.saturating_sub(1),
            ..anchor
        },
    }
}

/// The selection from cell `anchor` to cell `head`, both held; whole lines with `rows`.
pub(super) fn chosen(buffer: &Buffer, (anchor, head): (Caret, Caret), rows: bool) -> Vec<Edit> {
    let len = |line| letters(buffer, line).len();
    let forward = match rows {
        true => anchor.line <= head.line,
        false => (anchor.line, anchor.column) <= (head.line, head.column),
    };
    let (from, to) = match (rows, forward) {
        (false, true) => (anchor, head),
        (false, false) => (Caret::new(anchor.line, anchor.column + 1), head),
        (true, true) => (
            Caret::new(anchor.line, 0),
            Caret::new(head.line, len(head.line).saturating_sub(1)),
        ),
        (true, false) => (
            Caret::new(anchor.line, len(anchor.line)),
            Caret::new(head.line, 0),
        ),
    };
    vec![Edit::Move(Motion::To(from)), Edit::Extend(Motion::To(to))]
}

/// The letters from cell `anchor` to cell `head`, both held, a line a line; whole lines with `rows`.
fn copied(buffer: &Buffer, (anchor, head): (Caret, Caret), rows: bool) -> String {
    let ordered = (anchor.line, anchor.column) <= (head.line, head.column);
    let (top, foot) = if ordered {
        (anchor, head)
    } else {
        (head, anchor)
    };
    let lines: Vec<String> = (top.line..=foot.line)
        .map(|line| {
            let here = letters(buffer, line);
            let from = if rows || line != top.line {
                0
            } else {
                top.column
            };
            let to = match rows || line != foot.line {
                true => here.len(),
                false => foot.column + 1,
            };
            here[from.min(here.len())..to.min(here.len())]
                .iter()
                .collect()
        })
        .collect();
    lines.join("\n")
}

/// The caret where `a`, `A` or `I` start typing.
fn appended(buffer: &Buffer, head: Caret, spot: Spot) -> Edit {
    let here = letters(buffer, head.line);
    let column = match spot {
        Spot::After => (head.column + 1).min(here.len()),
        Spot::LineEnd => here.len(),
        Spot::FirstLetter => motion::first_letter(&here),
    };
    Edit::Move(Motion::To(Caret { column, ..head }))
}
