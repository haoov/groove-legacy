//! What a log's state marks over its rows: the caret, the selection, the search's hits.

use std::ops::Range;

use groove_controllers::workspace_service::display_of;

use super::Log;
use crate::components::cells::Wrap;
use crate::views::grid::RowKey;
use crate::views::grid::overlay::Marks;
use crate::{Focus, Ui};

/// The marks on the log's rows in `rows`, counted in its block.
pub(super) fn marks(ui: &Ui, log: &Log, rows: Range<usize>) -> Marks {
    let lines = line_of(log, rows.start).0..line_of(log, rows.end.saturating_sub(1)).0 + 1;
    let mut marks = Marks::default();
    let here = ui.focus == Focus::Middle && !ui.session.typing();
    let width = log.buffer.document().indent().width();
    let text = |line: usize| log.buffer.line(line).unwrap_or_default();
    let caret = log.buffer.caret();
    if here && lines.contains(&caret.line) {
        let line = text(caret.line);
        let col = display_of(&line, caret.column, width);
        let (key, col) = placed(log, caret.line, &wrap(log, &line, width), col);
        marks.cells.cursor = Some((key, col, false));
    }
    if here {
        marks.cells.selected = selected(log, lines.clone(), width);
    }
    let Some(find) = ui.session.find.as_ref() else {
        return marks;
    };
    let standing = find.here().map(|one| (one.row, one.range.clone()));
    for hit in find.hits.iter().filter(|one| lines.contains(&one.row)) {
        let line = text(hit.row);
        let cols = (
            display_of(&line, hit.range.start, width),
            display_of(&line, hit.range.end, width),
        );
        let on = standing.as_ref() == Some(&(hit.row, hit.range.clone()));
        marks.found.extend(
            cut(log, hit.row, &wrap(log, &line, width), cols).map(|(key, cols)| (key, cols, on)),
        );
    }
    marks
}

/// The row the caret stands on, while the log has the keys.
pub(super) fn caret(ui: &Ui, log: &Log) -> Option<RowKey> {
    let here = ui.focus == Focus::Middle && !ui.session.typing();
    let caret = log.buffer.caret();
    let text = log.buffer.line(caret.line).filter(|_| here)?;
    let width = log.buffer.document().indent().width();
    let col = display_of(&text, caret.column, width);
    Some(placed(log, caret.line, &wrap(log, &text, width), col).0)
}

/// Each selection's columns on the lines in `lines`, cut to the rows they cross.
fn selected(log: &Log, lines: Range<usize>, width: usize) -> Vec<(RowKey, (usize, usize))> {
    let mut out = Vec::new();
    for line in lines {
        let text = log.buffer.line(line).unwrap_or_default();
        let chars = text.chars().count();
        let on = log
            .buffer
            .selections()
            .iter()
            .find_map(|one| one.on(line, chars));
        let Some((from, to, through)) = on else {
            continue;
        };
        let to = display_of(&text, to, width) + usize::from(through);
        let from = display_of(&text, from, width);
        out.extend(cut(log, line, &wrap(log, &text, width), (from, to)));
    }
    out
}

/// The line row `row` shows, and its row among the line's.
fn line_of(log: &Log, row: usize) -> (usize, usize) {
    match &log.wrap {
        Some((starts, _)) => super::line_of(starts, row),
        None => (row, 0),
    }
}

/// The rows of `text`, line of the log, as the log wraps.
fn wrap(log: &Log, text: &str, width: usize) -> Wrap {
    let cols = log.wrap.as_ref().map_or(usize::MAX, |(_, cols)| *cols);
    Wrap::of(text, width, cols)
}

/// The row of the block column `col` of `line` stands on, and its column in that row.
fn placed(log: &Log, line: usize, wrap: &Wrap, col: usize) -> (RowKey, usize) {
    let start = match &log.wrap {
        Some((starts, _)) => starts.get(line).copied().unwrap_or(line),
        None => line,
    };
    let (part, inside) = wrap.at(col);
    ((log.key, start + part), inside)
}

/// The columns `(from, to)` of `line`, a piece for each row they cross.
fn cut<'a>(
    log: &'a Log,
    line: usize,
    wrap: &'a Wrap,
    (from, to): (usize, usize),
) -> impl Iterator<Item = (RowKey, (usize, usize))> + 'a {
    let rows = wrap.at(from).0..=wrap.at(to.saturating_sub(1).max(from)).0;
    rows.map(move |part| {
        let on = wrap.cells(part);
        let key = placed(log, line, wrap, on.start).0;
        (
            key,
            (
                from.max(on.start) - on.start,
                to.min(on.end).max(on.start) - on.start,
            ),
        )
    })
}
