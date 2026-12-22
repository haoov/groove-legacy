//! Where the text keys land on a buffer: a line's letters, `f t F T`, `w e b`.

use groove_controllers::workspace_service::Buffer;
use groove_types::Caret;
use groove_ui_kit::grid::motion::{self, Seek, Word};

/// Where `f t F T` land `times` over from `from`.
pub(super) fn sought(
    here: &[char],
    from: usize,
    seek: (Seek, char),
    times: usize,
) -> Option<usize> {
    let mut found = None;
    for _ in 0..times {
        let Some(one) = motion::sought(here, found.unwrap_or(from), seek) else {
            break;
        };
        found = Some(one);
    }
    found
}

/// The letters of `line`, its break left out.
pub(in crate::input::keys) fn letters(buffer: &Buffer, line: usize) -> Vec<char> {
    let text = buffer.line(line).unwrap_or_default();
    text.trim_end_matches(['\n', '\r']).chars().collect()
}

/// Where `w e b` land `times` over from the caret, as the line, the anchor and the cursor.
pub(super) fn words(
    buffer: &Buffer,
    head: Caret,
    word: Word,
    times: usize,
) -> Option<(usize, usize, usize)> {
    let mut landed = None;
    for _ in 0..times {
        let (line, column) = landed.map_or((head.line, head.column), |(line, _, at)| (line, at));
        let Some(one) = worded(buffer, (line, column), word) else {
            break;
        };
        landed = Some(one);
    }
    landed
}

/// Where `w e b` land from `column` of `line`, or on the line after or before.
fn worded(
    buffer: &Buffer,
    (line, column): (usize, usize),
    word: Word,
) -> Option<(usize, usize, usize)> {
    if let Some((anchor, at)) = motion::word(&letters(buffer, line), column, word) {
        return Some((line, anchor, at));
    }
    let line = match word {
        Word::Back => line.checked_sub(1)?,
        _ => Some(line + 1).filter(|one| *one < buffer.lines())?,
    };
    let (anchor, at) = motion::reached(&letters(buffer, line), word).unwrap_or((0, 0));
    Some((line, anchor, at))
}
