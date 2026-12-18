//! Tabs and wide characters as the surface counts them: in cells, for drawing, clicks and the caret.

use std::ops::Range;

use groove_types::Highlight;
use unicode_width::UnicodeWidthChar;

/// The cells `ch` takes at cell `at`: a tab runs out to the next stop, a wide character takes two.
fn cells(ch: char, at: usize, width: usize) -> usize {
    match ch {
        '\t' => stop(at, width),
        _ => ch.width().unwrap_or(0),
    }
}

/// Whether every character of the line takes one cell.
fn narrow(line: &str) -> bool {
    line.bytes().all(|byte| byte.is_ascii() && byte != b'\t')
}

/// The line with every tab run out to the next stop.
pub fn expand(line: &str, width: usize) -> String {
    if !line.contains('\t') {
        return line.to_string();
    }
    let mut out = String::with_capacity(line.len() + width);
    let mut at = 0;
    for ch in line.chars() {
        let wide = cells(ch, at, width);
        match ch {
            '\t' => out.push_str(&" ".repeat(wide)),
            _ => out.push(ch),
        }
        at += wide;
    }
    out
}

/// The cell a character of the line is drawn at.
pub fn display_of(line: &str, column: usize, width: usize) -> usize {
    if narrow(line) {
        return column;
    }
    let mut at = 0;
    for ch in line.chars().take(column) {
        at += cells(ch, at, width);
    }
    match line.contains('\t') {
        true => at,
        false => at + column.saturating_sub(line.chars().count()),
    }
}

/// The character a drawn cell belongs to: the tab or wide character it lands inside counts as one.
pub fn column_of(line: &str, display: usize, width: usize) -> usize {
    if narrow(line) {
        return display;
    }
    let mut at = 0;
    for (column, ch) in line.chars().enumerate() {
        if at >= display {
            return column;
        }
        at += cells(ch, at, width);
    }
    line.chars().count()
}

/// The rows the line takes at `cols` cells, each later row's first cell told to `each`.
pub fn breaks(line: &str, width: usize, cols: usize, mut each: impl FnMut(usize)) -> usize {
    let cols = cols.max(1);
    if narrow(line) {
        let rows = line.len().div_ceil(cols).max(1);
        (1..rows).for_each(|row| each(row * cols));
        return rows;
    }
    let (mut at, mut start, mut rows) = (0, 0, 1);
    for ch in line.chars() {
        let wide = cells(ch, at, width);
        while at >= start + cols {
            start += cols;
            each(start);
            rows += 1;
        }
        if wide == 2 && cols > 1 && at + wide > start + cols {
            start = at;
            each(start);
            rows += 1;
        }
        at += wide;
    }
    while at > start + cols {
        start += cols;
        each(start);
        rows += 1;
    }
    rows
}

/// The bytes of a line with no tab whose characters start on cells `on`, and the cells before the
/// first of them: one where a wide character from before `on` runs into it.
pub fn bytes_of(line: &str, on: Range<usize>) -> (Range<usize>, usize) {
    if line.is_ascii() {
        let from = on.start.min(line.len());
        return (from..on.end.min(line.len()).max(from), 0);
    }
    let (mut at, mut from, mut to) = (0, None, line.len());
    for (byte, ch) in line.char_indices() {
        if from.is_none() && at >= on.start {
            from = Some((byte, at - on.start));
        }
        if at >= on.end {
            to = byte;
            break;
        }
        at += cells(ch, at, 1);
    }
    let (from, lead) = from.unwrap_or((line.len(), 0));
    (from..to.max(from), lead)
}

/// The spans over the expanded line, for colouring what is drawn.
pub fn spans_of(spans: &[Highlight], line: &str, width: usize) -> Vec<Highlight> {
    if !line.contains('\t') {
        return spans.to_vec();
    }
    spans
        .iter()
        .map(|span| Highlight {
            range: byte_of(line, span.range.start, width)..byte_of(line, span.range.end, width),
            capture: span.capture,
        })
        .collect()
}

/// Where a byte of the line sits once the tabs before it are run out.
fn byte_of(line: &str, byte: usize, width: usize) -> usize {
    let mut at = 0;
    let mut column = 0;
    for (offset, ch) in line.char_indices() {
        if offset >= byte {
            return at;
        }
        let step = match ch {
            '\t' => stop(column, width),
            _ => ch.len_utf8(),
        };
        at += step;
        column += cells(ch, column, width);
    }
    at + byte.saturating_sub(line.len())
}

/// How many columns a tab at `column` runs out to.
/// The drawn column a line's text starts at, and its first character; none for a blank line.
pub(crate) fn indent_of(line: impl Iterator<Item = char>, width: usize) -> Option<(usize, char)> {
    let mut column = 0;
    for c in line {
        match c {
            ' ' => column += 1,
            '\t' => column += stop(column, width),
            '\n' | '\r' => return None,
            _ => return Some((column, c)),
        }
    }
    None
}

fn stop(column: usize, width: usize) -> usize {
    let width = width.max(1);
    width - column % width
}
