//! The row held, on its band.

use crate::shape::Panel;
use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};

pub fn here_ground<A: App>(ctx: &mut Ctx<'_, A>, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
}
