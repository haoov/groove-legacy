//! Typed text laid out on rows as wide as the room gives them.

use groove_controllers::workspace_service::Buffer;

/// The rows typed text takes at `cols`: each one's line, and its first and past-last character,
/// a long line broken after its last space that fits.
pub(crate) fn pieces(text: &str, cols: usize) -> Vec<(usize, usize, usize)> {
    let cols = cols.max(1);
    let mut out = Vec::new();
    for (line, body) in text.split('\n').enumerate() {
        let chars: Vec<char> = body.chars().collect();
        let mut start = 0;
        loop {
            let mut end = (start + cols).min(chars.len());
            if end < chars.len()
                && let Some(space) = chars[start..end].iter().rposition(|c| *c == ' ')
                && space > 0
            {
                end = start + space + 1;
            }
            out.push((line, start, end));
            if end >= chars.len() {
                break;
            }
            start = end;
        }
    }
    out
}

/// A row's words, the caret's column on it, and what is held on it.
pub(crate) type Marked = (String, Option<usize>, Option<(usize, usize, bool)>);

pub(crate) fn marked(buffer: &Buffer, (line, start, end): (usize, usize, usize)) -> Marked {
    let whole = buffer.line(line).unwrap_or_default();
    let chars = whole.chars().count();
    let tail = end >= chars;
    let body: String = whole.chars().skip(start).take(end - start).collect();
    let caret = buffer.caret();
    let on = caret.line == line && caret.column >= start && (caret.column < end || tail);
    let held = buffer
        .selections()
        .first()
        .and_then(|one| one.on(line, chars));
    let held = held.and_then(|(from, to, through)| {
        let (from, to) = (from.max(start), to.min(end));
        let kept = from < to || (from == to && to == end && through && tail);
        kept.then(|| (from - start, to - start, through && tail))
    });
    (body, on.then(|| caret.column - start), held)
}
