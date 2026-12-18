//! The rows of the whole change: every file under its own head, in the view's own side.

use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;

use groove_controllers::AppState;
use groove_controllers::workspace_service::{Aligned, Colours, Opened, display_of, shown};
use groove_types::{Caret, DiffView, Highlight, Row, RowKind};

use super::{Drawn, Marks, Side, caret, columns_in, held, matched, open, standing, text_of};
use crate::Ui;

/// The change's rows in `window`, or their pieces while the lines wrap.
pub(super) fn streamed(
    app: &AppState,
    ui: &Ui,
    view: DiffView,
    side: Side,
    window: Range<usize>,
) -> Vec<Drawn> {
    let wrapping = super::super::wrapping::wrap_of(app, ui);
    match wrapping {
        Some((starts, cols)) => super::super::wrapping::pieced(window, (&starts, cols), |rows| {
            whole(app, ui, (view, side), rows)
        }),
        None => whole(app, ui, (view, side), window),
    }
}

/// How many rows each row of the change takes at `cols` characters a row: its longer side's.
pub(in crate::views::session::diff) fn tall(
    app: &AppState,
    view: DiffView,
    cols: usize,
) -> Vec<usize> {
    let changes = &app.workspace.changes;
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

/// The rows of the change in `window`, whole.
fn whole(
    app: &AppState,
    ui: &Ui,
    (view, side): (DiffView, Side),
    window: Range<usize>,
) -> Vec<Drawn> {
    let changes = &app.workspace.changes;
    let colours = coloured(app, ui, window.clone());
    window
        .map(|row| match changes.at(row) {
            Some((file, at)) => {
                let side = file.row(at).map_or(side, |one| source(&one, view, side));
                one(
                    app,
                    ui,
                    file,
                    (row, at),
                    view,
                    side,
                    colours.get(file.path.as_str()),
                )
            }
            None => Drawn::default(),
        })
        .collect()
}

/// The colours of every file the window touches, asked for once a file a side.
fn coloured<'a>(
    app: &'a AppState,
    ui: &Ui,
    window: Range<usize>,
) -> BTreeMap<&'a str, (Rc<Colours>, Rc<Colours>)> {
    let changes = &app.workspace.changes;
    let mut bounds: BTreeMap<&str, (Range<usize>, Range<usize>)> = BTreeMap::new();
    for row in window {
        let Some((file, at)) = changes.at(row) else {
            continue;
        };
        let Some(one) = file.row(at) else {
            continue;
        };
        let (old, new) = bounds.entry(file.path.as_str()).or_default();
        stretch(old, one.old);
        stretch(new, one.new);
    }
    bounds
        .into_iter()
        .filter_map(|(path, (old, new))| {
            let (before, after) = app.workspace.sides(path)?;
            let stamp = (app.workspace.stamp, painted(app, path));
            let before = ui
                .session
                .kept
                .painted
                .of(before, path, true, (stamp.0, (0, 0)), old);
            let after = ui.session.kept.painted.of(after, path, false, stamp, new);
            Some((path, (before, after)))
        })
        .collect()
}

/// What the buffer of this file has been painted from, when it is the open one.
fn painted(app: &AppState, path: &str) -> (u64, u64) {
    open(app)
        .filter(|open| open.path == path)
        .map_or((0, 0), |open| open.new.painted())
}

/// The range grown to hold one more line.
fn stretch(range: &mut Range<usize>, line: Option<u32>) {
    let Some(at) = line.map(|at| at as usize) else {
        return;
    };
    *range = match range.start == range.end {
        true => at..at + 1,
        false => range.start.min(at)..range.end.max(at + 1),
    };
}

/// One row of one file, read from the side the view asks for.
fn one(
    app: &AppState,
    ui: &Ui,
    file: &Aligned,
    (on, at): (usize, usize),
    view: DiffView,
    side: Side,
    colours: Option<&(Rc<Colours>, Rc<Colours>)>,
) -> Drawn {
    let Some(row) = &file.row(at) else {
        return Drawn::default();
    };
    let line = match side {
        Side::Old => row.old,
        Side::New => row.new,
    };
    let here = open(app).filter(|open| open.path == file.path);
    let empty = blank(row, view, side);
    let text = text_on(app, (file, at), row, (view, side));
    let spans = spans_of(colours, side, line);
    let (drawn, spans) = shown(&text, &spans, file.indent);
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
    Drawn {
        text: drawn,
        spans,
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
fn blank(row: &Row, view: DiffView, side: Side) -> bool {
    let has = match side {
        Side::Old => row.old.is_some(),
        Side::New => row.new.is_some(),
    };
    view == DiffView::Split && !has
}

fn spans_of(
    colours: Option<&(Rc<Colours>, Rc<Colours>)>,
    side: Side,
    line: Option<u32>,
) -> Vec<Highlight> {
    let (Some(colours), Some(line)) = (colours, line) else {
        return Vec::new();
    };
    let found = match side {
        Side::Old => colours.0.of(line as usize),
        Side::New => colours.1.of(line as usize),
    };
    found.to_vec()
}

/// The caret's column when this row is its line; a removed line takes none.
fn on_row(caret: Option<Caret>, row: &Row, file: &Opened, width: usize) -> Option<usize> {
    let caret = caret?;
    let shows = row.new == Some(caret.line as u32) && row.kind != RowKind::Removed;
    let text = text_of(&file.new, caret.line);
    shows.then(|| display_of(&text, caret.column, width))
}

/// The file a row's line is read from: a pane's own side in split, else the row's side.
fn source(row: &Row, view: DiffView, side: Side) -> Side {
    match (view, row.kind) {
        (DiffView::Split, _) => side,
        (_, RowKind::Removed) => Side::Old,
        _ => Side::New,
    }
}

/// In split a row with nothing on this side draws blank and carries no ground.
fn kind(row: &Row, view: DiffView, side: Side) -> RowKind {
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
