//! A region's status line at its foot.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::shape::from_bottom;

/// Takes a bar off the foot of `room` and grounds it; returns the line.
pub fn status_line<A: App>(ctx: &mut Ctx<'_, A>, room: &mut Rect) -> Rect {
    let line = from_bottom(room, ctx.tokens.bar, 0.0);
    ctx.quad(line, ctx.styles.glass_card());
    line
}
