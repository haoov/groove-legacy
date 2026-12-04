//! The corner a card is resized by: two short diagonal strokes in its bottom-right.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;

/// The grip in the bottom-right of `rect`, in `role`.
pub fn grip<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, role: Role) {
    let (right, bottom) = (rect.right(), rect.bottom());
    let (width, color) = (ctx.tokens.hairline * 2.0, ctx.styles.color(role));
    let long = rect.w.min(rect.h) - ctx.tokens.xs;
    for size in [long, long / 2.0] {
        ctx.segment((right - size, bottom), (right, bottom - size), width, color);
    }
}
