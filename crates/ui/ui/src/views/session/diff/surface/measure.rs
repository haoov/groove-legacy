//! How many characters a row holds this frame: a note's, and a line of code's while it wraps.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::DiffView;

use super::{chars_of, halves, numbers};
use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::views::session::Face;

/// The characters a row of code holds, kept for the wrap to read; the view drawn.
pub(super) fn code_cols(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), rect: Rect) -> Face {
    let view = ui.session.face();
    let chars = chars_of(ctx, numbers(app, ui, view), rect, (0.0, 0.0));
    let room = rect.right() - chars.left - ctx.tokens.md;
    ui.session
        .kept
        .wrapping
        .measured((room / chars.advance).floor().max(0.0) as usize);
    view
}

/// The cells a thread's words take before its mark.
const NOTE_WORDS: usize = 2;

/// How many characters a note row holds this frame, in the surface that draws the notes.
pub(in crate::views::session::diff) fn note_cols(
    ctx: &mut Ctx,
    body: Rect,
    app: &AppState,
    ui: &Ui,
) -> usize {
    let view = ui.session.face();
    let rect = match view {
        Face::Stream(DiffView::Split) => halves(ctx, body).1,
        _ => body,
    };
    let text = chars_of(ctx, numbers(app, ui, view), rect, (0.0, 0.0)).left;
    let room = rect.right() - ctx.tokens.md - text;
    let words = (room / cell(ctx)).floor().max(0.0) as usize;
    words.saturating_sub(NOTE_WORDS)
}
