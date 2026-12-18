//! How many characters a row of code holds this frame, for the wrap to read.

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::{chars_of, numbers};
use crate::Ui;
use crate::ctx::Ctx;
use crate::views::session::Face;

/// The characters a row of code holds, kept for the wrap to read; the view drawn.
pub(super) fn code_cols(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), rect: Rect) -> Face {
    let view = ui.session.face();
    let chars = chars_of(ctx, numbers(app, ui, view), rect, (0.0, 0.0));
    let room = rect.right() - chars.left - ctx.tokens.md;
    ui.session
        .coded()
        .wrapping
        .measured((room / chars.advance).floor().max(0.0) as usize);
    view
}
