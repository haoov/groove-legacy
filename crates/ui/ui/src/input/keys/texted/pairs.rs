//! `mi` and `ma` on a buffer: the brackets or quotes around the caret, else the next ones.

use groove_controllers::workspace_service::Buffer;
use groove_types::Caret;

use super::moves::letters;

/// The pair opened by `open` around `head` or after it: inside with `inner`, else whole.
pub(super) fn picked(
    buffer: &Buffer,
    head: Caret,
    (open, inner): (char, bool),
) -> Option<(Caret, Caret)> {
    match open {
        '"' | '\'' | '`' => quoted(buffer, head, (open, inner)),
        _ => bracketed(buffer, head, (open, inner)),
    }
}

/// The quotes on the caret's line around it, else the next pair after it.
fn quoted(buffer: &Buffer, head: Caret, (quote, inner): (char, bool)) -> Option<(Caret, Caret)> {
    let here = letters(buffer, head.line);
    let marks: Vec<usize> = (0..here.len())
        .filter(|at| here[*at] == quote && (*at == 0 || here[at - 1] != '\\'))
        .collect();
    let (open, close) = marks
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[open, close]| (*open, *close))
        .find(|(_, close)| *close >= head.column)?;
    let (from, to) = if inner {
        (open + 1, close.checked_sub(1)?)
    } else {
        (open, close)
    };
    (from <= to).then(|| (Caret::new(head.line, from), Caret::new(head.line, to)))
}

/// The brackets that hold the caret, else the next ones after it, across lines.
fn bracketed(buffer: &Buffer, head: Caret, (open, inner): (char, bool)) -> Option<(Caret, Caret)> {
    let close = match open {
        '(' => ')',
        '[' => ']',
        _ => '}',
    };
    let cells: Vec<(usize, usize, char)> = (0..buffer.lines())
        .flat_map(|line| {
            let here = letters(buffer, line);
            let ends = here.into_iter().chain(['\n']).enumerate();
            ends.map(move |(column, one)| (line, column, one))
                .collect::<Vec<_>>()
        })
        .collect();
    let at = cells
        .iter()
        .position(|(line, column, _)| (*line, *column) >= (head.line, head.column))?;
    let start = if cells[at].2 == close {
        at.checked_sub(1)?
    } else {
        at
    };
    let around = matched(cells[..=start].iter().rev().map(|one| one.2), (open, close));
    let next = || Some(at + cells[at..].iter().position(|one| one.2 == open)?);
    let opened = around.map(|one| start - one).or_else(next)?;
    let closed = opened + 1 + matched(cells[opened + 1..].iter().map(|one| one.2), (close, open))?;
    let (from, to) = if inner {
        (opened + 1, closed.checked_sub(1)?)
    } else {
        (opened, closed)
    };
    let caret = |at: usize| Caret::new(cells[at].0, cells[at].1);
    (from <= to).then(|| (caret(from), caret(to)))
}

/// How far into `letters` the `seek` letter stands that no `other` before it pairs.
fn matched(letters: impl Iterator<Item = char>, (seek, other): (char, char)) -> Option<usize> {
    let mut depth = 0usize;
    for (at, one) in letters.enumerate() {
        if one == other {
            depth += 1;
        } else if one == seek {
            match depth {
                0 => return Some(at),
                _ => depth -= 1,
            }
        }
    }
    None
}
