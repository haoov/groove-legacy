//! The row held, on its faint ground.

use groove_gfx::Rect;
use groove_ui_kit::shape::{Panel, ruled};

use crate::ctx::Ctx;

/// The held row's faint ground and rule.
pub(crate) fn here(ctx: &mut Ctx, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
    ruled(ctx, line, ctx.styles.here());
}
