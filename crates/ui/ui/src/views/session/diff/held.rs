//! The row NORMAL holds where no line of the file stands: a thread's, a gap's, a deleted line's.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::shape::{Panel, band, ruled};

use crate::Ui;
use crate::ctx::Ctx;

/// The surface row held, while the caret has not moved since it was held.
pub(crate) fn held(app: &AppState, ui: &Ui) -> Option<usize> {
    let (surface, row, caret) = ui.session.held_row?;
    let now = super::edited(app, ui)?.buffer.caret();
    (surface == ui.session.surface() && caret == now).then_some(row)
}

/// The held row's band across `rect` while the window shows it, as the grid's held row stands.
pub(super) fn banded(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    rect: Rect,
    (window, scroll, shown): (std::ops::Range<usize>, f32, bool),
) {
    let Some(row) = held(app, ui).filter(|row| shown && window.contains(row)) else {
        return;
    };
    let line = ctx.tokens.line;
    let at = band(rect, row as f32 * line - scroll, line);
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, at);
    ruled(ctx, at, ctx.styles.here());
}
