//! Where the rows are drawn: one column, or the two sides beside each other.

use std::ops::Range;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::DiffView;

mod filed;
pub(super) mod marks;
mod measure;
mod streamed;

use super::row::Side;
use super::wrapping::{UNWRAPPED, line_of, wrap_of};
use crate::Ui;
use crate::components::{Gutters, across_extent, chars_of, height};
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};
use crate::views::session::Face;

pub(super) fn rows(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    match ui.session.face() {
        Face::Stream(DiffView::Split) => beside(ctx, body, app, ui),
        Face::File => filed::surface(ctx, body, app, ui),
        Face::Stream(_) => streamed::surface(ctx, body, (app, ui), (Side::New, true)),
    }
}

/// The old on the left, the new on the right, one alignment between them.
fn beside(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    let (left, right) = groove_ui_kit::shape::halves(body, ctx.tokens.hairline);
    let rule = ctx.styles.line();
    groove_ui_kit::shape::side_rule(ctx, body, left.right(), rule);
    streamed::surface(ctx, left, (app, ui), (Side::Old, false));
    streamed::surface(ctx, right, (app, ui), (Side::New, true));
}

/// How far the surface is scrolled down, inside what its `total` rows allow.
fn scroll_of(ctx: &mut Ctx, ui: &Ui, rect: Rect, total: usize) -> f32 {
    let extent = (height(ctx, total) - rect.h).max(0.0);
    ctx.app
        .hits
        .scrolls(Scroller::Code(ui.session.surface()), extent);
    ui.session.scroll().min(extent)
}

/// How far the rows in view are scrolled sideways, inside what the `widest` of them allows.
fn across_of(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    numbers: Gutters,
    rect: Rect,
    widest: usize,
) -> f32 {
    let wraps = wrap_of(app, ui).is_some_and(|(_, cols)| cols < UNWRAPPED);
    let reach = match wraps {
        true => 0.0,
        false => across_extent(ctx, numbers, rect, widest),
    };
    ctx.app
        .hits
        .scrolls(Scroller::Across(ui.session.surface()), reach);
    ui.session.across().min(reach)
}

/// The rows in view, and where a caret can land in them.
fn asks(
    ctx: &mut Ctx,
    (surface, rect): (crate::views::session::Surface, Rect),
    (rows, numbers, (scroll, across)): (Range<usize>, Gutters, (f32, f32)),
) {
    ctx.app.hits.showing(surface, rows);
    ctx.hit(rect, Target::Code);
    ctx.app.hits.code_at(surface, rect);
    let chars = chars_of(ctx, numbers, rect, (scroll, across));
    ctx.app.hits.characters(surface, chars);
}

/// The lines the rows in `window` show.
fn lines_of(window: Range<usize>, starts: Option<&[usize]>) -> Range<usize> {
    let Some(starts) = starts else {
        return window;
    };
    let first = line_of(starts, window.start).0;
    let last = line_of(starts, window.end.saturating_sub(1)).0;
    first..(last + 1).max(first)
}

/// How wide the line numbers stand: one column a side in split and file, two in inline.
pub(super) fn numbers(app: &AppState, ui: &Ui, view: Face) -> Gutters {
    let digits = match view {
        Face::File => match super::row::edited(app, ui) {
            Some(editor) => editor.buffer.lines().to_string().len(),
            None => 1,
        },
        _ => super::diffed(app, ui).changes.digits(),
    };
    Gutters {
        cells: match view {
            Face::Stream(DiffView::Inline) => 2,
            _ => 1,
        },
        digits,
        marks: !super::readonly(app, ui),
        folds: view == Face::File,
    }
}
