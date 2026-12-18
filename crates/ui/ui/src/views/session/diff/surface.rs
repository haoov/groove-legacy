//! Where the rows are drawn: one column, or the two sides beside each other.

use groove_gfx::Rect;
use groove_types::{DiffView, RowKind};

use groove_controllers::AppState;

mod filed;
mod marks;
mod measure;

pub(super) use measure::note_cols;

use super::notes::{Inline, Slot};
use super::row::{Drawn, Marks, Side, count, drawn};
use super::words::{Words, words_of};
use crate::Ui;
use crate::components::{
    Acting, Gutters, Line, Noted, Outline, Rows, across_extent, chars_of, code, height, visible,
};
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};
use crate::views::session::Face;

pub(super) fn rows(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui, inline: &Inline) {
    match ui.session.face() {
        Face::Stream(DiffView::Split) => beside(ctx, body, app, ui, inline),
        Face::File if inline.is_empty() => filed::surface(ctx, body, app, ui),
        _ => surface(ctx, body, app, ui, inline, (Side::New, true)),
    }
}

/// The old side's rect and the new side's, a hairline between them.
fn halves(ctx: &Ctx, body: Rect) -> (Rect, Rect) {
    groove_ui_kit::shape::halves(body, ctx.tokens.hairline)
}

/// The old on the left, the new on the right, one alignment between them.
fn beside(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui, inline: &Inline) {
    let (left, right) = halves(ctx, body);
    let rule = ctx.styles.line();
    groove_ui_kit::shape::side_rule(ctx, body, left.right(), rule);
    surface(ctx, left, app, ui, inline, (Side::Old, false));
    surface(ctx, right, app, ui, inline, (Side::New, true));
}

/// Draws the rows the surface has room for, and says where a click can land.
fn surface(
    ctx: &mut Ctx,
    rect: Rect,
    app: &AppState,
    ui: &Ui,
    inline: &Inline,
    (side, clickable): (Side, bool),
) {
    let view = measure::code_cols(ctx, (app, ui), rect);
    let total = inline.total(count(app, ui, view));
    let scroll = scroll_of(ctx, ui, rect, total);
    let window = visible(ctx, rect, total, scroll);
    let slots: Vec<Slot> = window.clone().map(|row| inline.slot(row)).collect();
    let code_rows = inline.code_window(window.clone());
    let rows = drawn(app, ui, view, side, code_rows.clone());
    let gutters = gutters_of(&rows);
    let words = words_in(app, ui, &slots, inline);
    let said = super::blame::shown(ctx, app, ui, side != Side::Old);
    let marks = inline.marks(app, &slots);
    let held = Held {
        slots: &slots,
        rows: &rows,
        gutters: &gutters,
        words: &words,
        marks: &marks,
        first: code_rows.start,
        notes: side != Side::Old,
        said: said.as_ref(),
    };
    let lines = lines_of(ctx, app, held);
    let numbers = numbers(app, ui, view);
    let across = across_of(ctx, (app, ui), numbers, rect, &rows);
    if clickable {
        let at = (code_rows.clone(), numbers, (scroll, across));
        asks(ctx, (ui.session.surface(), rect), at);
    }
    super::held::banded(ctx, (app, ui), rect, (window.clone(), scroll, clickable));
    let laid = Rows {
        lines: &lines,
        first: window.start,
        gutters: numbers,
        across,
    };
    let drawn = code(ctx, rect, laid, scroll);
    if clickable {
        let at = (numbers, view, side, rect);
        super::offers::marks(ctx, &drawn, &slots, &rows, code_rows.start, at);
    }
}

/// The words each slot of the window draws.
fn words_in(app: &AppState, ui: &Ui, slots: &[Slot], inline: &Inline) -> Vec<Words> {
    slots
        .iter()
        .map(|slot| words_of(app, ui, *slot, inline))
        .collect()
}

/// How far the surface is scrolled down, inside what its `total` rows allow.
fn scroll_of(ctx: &mut Ctx, ui: &Ui, rect: Rect, total: usize) -> f32 {
    let extent = (height(ctx, total) - rect.h).max(0.0);
    ctx.app
        .hits
        .scrolls(Scroller::Code(ui.session.surface()), extent);
    ui.session.scroll().min(extent)
}

/// How far the rows in view are scrolled sideways, inside what their widest allows.
fn across_of(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    numbers: Gutters,
    rect: Rect,
    rows: &[Drawn],
) -> f32 {
    let wraps = super::wrapping::wrap_of(app, ui)
        .is_some_and(|(_, cols)| cols < super::wrapping::UNWRAPPED);
    let reach = match wraps {
        true => 0.0,
        false => across_extent(ctx, numbers, rect, rows.iter().map(|row| row.text.as_str())),
    };
    ctx.app
        .hits
        .scrolls(Scroller::Across(ui.session.surface()), reach);
    ui.session.across().min(reach)
}

/// What every row of the view says in its number columns.
fn gutters_of(rows: &[Drawn]) -> Vec<Vec<&str>> {
    rows.iter()
        .map(|row| row.gutters.iter().map(String::as_str).collect())
        .collect()
}

/// The rows in view, and where a caret can land in them.
fn asks(
    ctx: &mut Ctx,
    (surface, rect): (crate::views::session::Surface, Rect),
    (rows, numbers, (scroll, across)): (std::ops::Range<usize>, Gutters, (f32, f32)),
) {
    ctx.app.hits.showing(surface, rows);
    ctx.hit(rect, Target::Code);
    ctx.app.hits.code_at(surface, rect);
    let chars = chars_of(ctx, numbers, rect, (scroll, across));
    ctx.app.hits.characters(surface, chars);
}

/// What the surface holds for the rows it is about to draw.
struct Held<'a> {
    slots: &'a [Slot],
    rows: &'a [Drawn],
    gutters: &'a [Vec<&'a str>],
    words: &'a [Words],
    /// Which rows of the window a note stands on, and the tile each carries.
    marks: &'a [(bool, Option<super::notes::Tiled>)],
    /// The row of the view the first of `rows` is.
    first: usize,
    /// Whether this side draws the notes; the old side of a split keeps their rows blank.
    notes: bool,
    /// The blame of the line the caret rests on.
    said: Option<&'a super::blame::Said>,
}

/// Every row of the window as the code widget takes it.
fn lines_of<'a>(ctx: &mut Ctx, app: &AppState, held: Held<'a>) -> Vec<Line<'a>> {
    let lines: Vec<Line<'a>> = held
        .slots
        .iter()
        .enumerate()
        .map(|(on, slot)| match slot {
            Slot::Note { .. } | Slot::Acts { .. } | Slot::Typed { .. } | Slot::Pad
                if !held.notes =>
            {
                Line::new("")
            }
            Slot::Code(at) => match held.rows.get(at - held.first) {
                Some(row) => lined(ctx, row, &held.gutters[at - held.first])
                    .noted(held.marks[on].0)
                    .tile(held.marks[on].1.clone().filter(|_| held.notes))
                    .blame(super::blame::on(row, held.said)),
                None => Line::new(""),
            },
            Slot::Note { at, .. } => {
                let resolved = app.delivery.shown.get(*at).is_some_and(|one| one.resolved);
                said(&held.words[on], resolved)
            }
            Slot::Pad => Line::pad(),
            Slot::Footer => Line::footer(),
            Slot::Acts { at } => match app.delivery.shown.get(*at) {
                Some(note) => Line::acting(Acting {
                    thread: note.thread.clone(),
                    resolved: note.resolved,
                }),
                None => Line::new(""),
            },
            Slot::Typed { .. } => said(&held.words[on], false)
                .caret(held.words[on].caret)
                .held(held.words[on].held),
        })
        .collect();
    lines
}

/// A row of a note, from what it says.
fn said(words: &Words, resolved: bool) -> Line<'_> {
    let noted = Noted {
        resolved,
        prose: words.prose.as_ref(),
        head: words.head.as_ref(),
        field: words.field,
    };
    Line::note(&words.body, noted)
}

/// One row as the code widget takes it: a gap, or a line of text.
fn lined<'a>(ctx: &mut Ctx, row: &'a Drawn, gutters: &'a [&'a str]) -> Line<'a> {
    if let RowKind::Gap(_) = row.kind {
        return Line::banner(&row.text);
    }
    let line = Line::new(&row.text)
        .gutters(gutters)
        .spans(&row.spans)
        .gutter(ctx.styles.gutter(row.kind))
        .empty(row.empty);
    marked(ctx, line, &row.marks, row.kind)
}

/// `line` with what `marks` draws over it, grounded as a row of `kind`.
pub(super) fn marked<'a>(ctx: &Ctx, line: Line<'a>, marks: &'a Marks, kind: RowKind) -> Line<'a> {
    let line = line
        .words(&marks.words, ctx.styles.word(kind, marks.mark))
        .found(&marks.found)
        .standing(marks.standing)
        .faults(&marks.faults)
        .mark(marks.mark.map(|mark| ctx.styles.mark(mark)))
        .caret(marks.caret)
        .held(marks.held)
        .outline(Outline {
            occurs: &marks.outline.occurs,
            guides: &marks.outline.guides,
            fold: marks.outline.fold,
        });
    match ctx.styles.row_ground(kind) {
        Some(color) => line.ground(color),
        None => line,
    }
}

/// How wide the line numbers stand: one column a side in split and file, two in inline.
pub(super) fn numbers(app: &AppState, ui: &Ui, view: Face) -> Gutters {
    let digits = match view {
        Face::File => match super::row::edited(app, ui) {
            Some(editor) => editor.buffer.lines().to_string().len(),
            None => 1,
        },
        _ => app.workspace.changes.digits(),
    };
    Gutters {
        cells: match view {
            Face::Stream(DiffView::Inline) => 2,
            _ => 1,
        },
        digits,
        marks: !app.workspace.readonly(),
        folds: view == Face::File,
    }
}
