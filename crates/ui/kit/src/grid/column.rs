//! The row held, on its faint ground.

use crate::shape::{Panel, ruled};
use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};

/// The held row's faint ground and rule.
pub fn here<A: App>(ctx: &mut Ctx<'_, A>, line: Rect) {
    here_ground(ctx, line);
    here_rules(ctx, line);
}

pub fn here_ground<A: App>(ctx: &mut Ctx<'_, A>, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
}

/// The rules over and under the held row, drawn over what marks its text.
pub fn here_rules<A: App>(ctx: &mut Ctx<'_, A>, line: Rect) {
    ruled(ctx, line, ctx.styles.here());
}
