//! The rows of the change: what each draws besides its text, in the view's own side.

use std::ops::Range;

use groove_controllers::AppState;
use groove_controllers::workspace_service::{Aligned, Opened, display_of};
use groove_types::{Caret, DiffView, Row, RowKind};

use super::{Marks, Side, caret, columns_in, held, matched, open, standing, text_of};
use crate::Ui;

/// A row of the change as its marks need it: its text as typed, its cells, numbers and kind.
#[derive(Default)]
pub(in crate::views::session::diff) struct Streamed {
    pub(in crate::views::session::diff) text: String,
    pub(in crate::views::session::diff) cells: usize,
    pub(in crate::views::session::diff) gutters: Vec<String>,
    pub(in crate::views::session::diff) kind: RowKind,
    /// A side of a split row with no line on it.
    pub(in crate::views::session::diff) empty: bool,
    pub(in crate::views::session::diff) marks: Marks,
}

/// How many rows each row of the change takes at `cols` characters a row: its longer side's.
pub(in crate::views::session::diff) fn tall(
    (app, ui): (&AppState, &Ui),
    view: DiffView,
    cols: usize,
) -> Vec<usize> {
    let changes = &super::super::diffed(app, ui).changes;
    let parts = super::super::wrapping::parts;
    (0..changes.rows())
        .map(|row| {
            let Some((file, at)) = changes.at(row) else {
                return 1;
            };
            let Some(one) = file
                .row(at)
                .filter(|one| !matches!(one.kind, RowKind::Gap(_)))
            else {
                return 1;
            };
            let sides = match view {
                DiffView::Split => vec![Side::Old, Side::New],
                DiffView::Inline => vec![source(&one, view, Side::New)],
            };
            let text = |side| text_on(app, (file, at), &one, (view, side));
            let each = sides
                .into_iter()
                .map(|side| parts(&text(side), file.indent, cols));
            each.max().unwrap_or(1)
        })
        .collect()
}

/// The marks of the change's rows in `rows`, read from the side the view asks for; no colour read.
pub(in crate::views::session::diff) fn marked(
    app: &AppState,
    ui: &Ui,
    (view, side): (DiffView, Side),
    rows: Range<usize>,
) -> Vec<Streamed> {
    let changes = &super::super::diffed(app, ui).changes;
    rows.map(|row| match changes.at(row) {
        Some((file, at)) => {
            let side = file.row(at).map_or(side, |one| source(&one, view, side));
            one(app, ui, file, (row, at), (view, side))
        }
        None => Streamed::default(),
    })
    .collect()
}

/// One row of one file, read from the side the view asks for.
fn one(
    app: &AppState,
    ui: &Ui,
    file: &Aligned,
    (on, at): (usize, usize),
    (view, side): (DiffView, Side),
) -> Streamed {
    let Some(row) = &file.row(at) else {
        return Streamed::default();
    };
    let line = match side {
        Side::Old => row.old,
        Side::New => row.new,
    };
    let here = open(app).filter(|open| open.path == file.path);
    let empty = blank(row, view, side);
    let text = text_on(app, (file, at), row, (view, side));
    let faults = match (side, line) {
        (Side::New, Some(line)) if !empty => {
            let found = super::super::faults::of(app, &file.path, line as usize);
            super::super::faults::on(found, line as usize, &text, file.indent)
        }
        _ => Vec::new(),
    };
    let marks = Marks {
        faults,
        outline: super::worded(ui, &text, file.indent),
        words: columns_in(file.words(at), &text, file.indent),
        found: matched(ui, on, &text, file.indent),
        standing: standing(ui, on, &text, file.indent),
        caret: here.and_then(|open| on_row(caret(ui, &open.new), row, open, file.indent)),
        held: here.and_then(|open| row.new.and_then(|line| held(&open.new, ui, line as usize))),
        mark: None,
    };
    Streamed {
        cells: display_of(&text, text.chars().count(), file.indent),
        text,
        gutters: gutters(row, view, side),
        kind: kind(row, view, side),
        empty,
        marks,
    }
}

/// What a row shows on `side`: the buffer's line for the file being edited, else the change's.
fn text_on(
    app: &AppState,
    (file, at): (&Aligned, usize),
    row: &Row,
    (view, side): (DiffView, Side),
) -> String {
    if blank(row, view, side) {
        return String::new();
    }
    let line = match side {
        Side::Old => row.old,
        Side::New => row.new,
    };
    let here = open(app).filter(|open| open.path == file.path);
    live(here, side, line).unwrap_or_else(|| file.text(at))
}

/// The row's line as the buffer holds it now, for the file being edited.
fn live(open: Option<&Opened>, side: Side, line: Option<u32>) -> Option<String> {
    let (open, line) = (open?, line? as usize);
    let text = match side {
        Side::Old => open.old.line(line),
        Side::New => open.new.line(line),
    };
    Some(text?.to_string())
}

/// A row with nothing on this side shows nothing, whatever its own side holds.
pub(in crate::views::session::diff) fn blank(row: &Row, view: DiffView, side: Side) -> bool {
    let has = match side {
        Side::Old => row.old.is_some(),
        Side::New => row.new.is_some(),
    };
    view == DiffView::Split && !has
}

/// The caret's column when this row is its line; a removed line takes none.
fn on_row(caret: Option<Caret>, row: &Row, file: &Opened, width: usize) -> Option<usize> {
    let caret = caret?;
    let shows = row.new == Some(caret.line as u32) && row.kind != RowKind::Removed;
    let text = text_of(&file.new, caret.line);
    shows.then(|| display_of(&text, caret.column, width))
}

/// The file a row's line is read from: a pane's own side in split, else the row's side.
pub(in crate::views::session::diff) fn source(row: &Row, view: DiffView, side: Side) -> Side {
    match (view, row.kind) {
        (DiffView::Split, _) => side,
        (_, RowKind::Removed) => Side::Old,
        _ => Side::New,
    }
}

/// In split a row with nothing on this side draws blank and carries no ground.
pub(in crate::views::session::diff) fn kind(row: &Row, view: DiffView, side: Side) -> RowKind {
    match (view, row.kind, side) {
        (DiffView::Split, RowKind::Added, Side::Old) => RowKind::Context,
        (DiffView::Split, RowKind::Removed, Side::New) => RowKind::Context,
        _ => row.kind,
    }
}

/// Where the line sits: one number a side in split, else the row's own.
fn gutters(row: &Row, view: DiffView, side: Side) -> Vec<String> {
    let number = |at: Option<u32>| at.map(|at| (at + 1).to_string()).unwrap_or_default();
    match (view, row.kind) {
        (_, RowKind::Gap(_)) => Vec::new(),
        (DiffView::Split, _) => match side {
            Side::Old => vec![number(row.old)],
            Side::New => vec![number(row.new)],
        },
        (DiffView::Inline, RowKind::Removed) => vec![number(row.old), String::new()],
        (DiffView::Inline, _) => vec![String::new(), number(row.new)],
    }
}
