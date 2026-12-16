//! The rows in sight drawn down the column, the row held on its faint ground.

use groove_gfx::Rect;
use groove_ui_kit::shape::{Panel, band, ruled};

use super::Sight;
use crate::ctx::Ctx;

pub(crate) fn column<L>(
    ctx: &mut Ctx,
    (body, sight, scroll): (Rect, Sight, f32),
    held: Option<usize>,
    rows: Vec<(usize, L)>,
    mut draw: impl FnMut(&mut Ctx, Rect, &L),
) {
    if let Some(at) = held {
        here(ctx, band(body, sight.y(at, scroll), sight.line));
    }
    for (at, one) in rows {
        draw(ctx, band(body, sight.y(at, scroll), sight.line), &one);
    }
}

/// The held row's faint ground and rule.
pub(crate) fn here(ctx: &mut Ctx, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
    ruled(ctx, line, ctx.styles.here());
}
