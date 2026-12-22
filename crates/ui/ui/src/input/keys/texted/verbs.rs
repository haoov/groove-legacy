//! `d c x r p P u U o O` on the selection from cell `anchor` to cell `head`.

use groove_controllers::workspace_service::Buffer;
use groove_types::{Caret, Edit, Motion};

use super::{Texted, chosen, letters};
use crate::keymap::Normal;

/// What verb `act` does to the selection, whole lines with `rows`, `times` over for undo.
pub(super) fn acted(
    act: Normal,
    buffer: &Buffer,
    (anchor, head): (Caret, Caret),
    (rows, times): (bool, usize),
) -> Option<Texted> {
    let (from, to) = spanned(buffer, (anchor, head), rows);
    let held = vec![Edit::Move(Motion::To(from)), Edit::Extend(Motion::To(to))];
    Some(match act {
        Normal::Erase(typing) => Texted::Cut {
            copy: None,
            edits: [held, vec![Edit::Delete]].concat(),
            typing,
        },
        Normal::Cut => Texted::Cut {
            copy: Some(between(buffer, (from, to))),
            edits: [held, vec![Edit::Delete]].concat(),
            typing: false,
        },
        Normal::Replaced(letter) => {
            let text = between(buffer, (from, to));
            let over = text
                .chars()
                .map(|one| if one == '\n' { one } else { letter });
            let back = chosen(buffer, (anchor, head), rows);
            Texted::Edits([held, vec![Edit::Insert(over.collect())], back].concat())
        }
        Normal::Put(after) => Texted::Put(vec![Edit::Move(Motion::To(put(
            buffer,
            (anchor, head),
            after,
        )))]),
        Normal::Undo(redo) => {
            Texted::Edits(vec![if redo { Edit::Redo } else { Edit::Undo }; times])
        }
        Normal::Opened(above) => Texted::Type(opened(buffer, head.line, above)),
        _ => return None,
    })
}

/// The carets around what the selection holds: a line's break once it holds the whole line.
fn spanned(buffer: &Buffer, (anchor, head): (Caret, Caret), rows: bool) -> (Caret, Caret) {
    let (top, foot) = ordered(anchor, head);
    let len = |line| letters(buffer, line).len();
    let below = foot.line + 1 < buffer.lines();
    if rows {
        return match (below, top.line) {
            (true, _) => (Caret::new(top.line, 0), Caret::new(foot.line + 1, 0)),
            (false, 0) => (Caret::new(0, 0), Caret::new(foot.line, len(foot.line))),
            (false, up) => (
                Caret::new(up - 1, len(up - 1)),
                Caret::new(foot.line, len(foot.line)),
            ),
        };
    }
    let past = foot.column + 1;
    match past > len(foot.line) && below {
        true => (top, Caret::new(foot.line + 1, 0)),
        false => (top, Caret::new(foot.line, past.min(len(foot.line)))),
    }
}

fn ordered(one: Caret, other: Caret) -> (Caret, Caret) {
    match (one.line, one.column) <= (other.line, other.column) {
        true => (one, other),
        false => (other, one),
    }
}

/// The text from caret `from` to caret `to`, its line breaks kept.
fn between(buffer: &Buffer, (from, to): (Caret, Caret)) -> String {
    let lines = (from.line..=to.line).map(|line| {
        let here = letters(buffer, line);
        let start = if line == from.line { from.column } else { 0 };
        let end = if line == to.line {
            to.column
        } else {
            here.len()
        };
        here[start.min(here.len())..end.min(here.len())]
            .iter()
            .collect::<String>()
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Where `p` puts the clipboard: past the selection's last letter; `P` before its first.
fn put(buffer: &Buffer, (anchor, head): (Caret, Caret), after: bool) -> Caret {
    let (top, foot) = ordered(anchor, head);
    match after {
        true => Caret::new(
            foot.line,
            (foot.column + 1).min(letters(buffer, foot.line).len()),
        ),
        false => top,
    }
}

/// The edits that open an empty line under or over `line`, the caret on it.
fn opened(buffer: &Buffer, line: usize, above: bool) -> Vec<Edit> {
    let end = |line| Caret::new(line, letters(buffer, line).len());
    let to = |caret| Edit::Move(Motion::To(caret));
    match (above, line) {
        (false, _) => vec![to(end(line)), Edit::Newline],
        (true, 0) => vec![
            to(Caret::new(0, 0)),
            Edit::Insert("\n".into()),
            to(Caret::new(0, 0)),
        ],
        (true, _) => vec![to(end(line - 1)), Edit::Newline],
    }
}
