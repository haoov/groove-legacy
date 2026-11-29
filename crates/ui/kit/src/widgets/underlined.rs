//! Tabs set in a panel's head: plain words, the held one underlined in the accent.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::shape::{from_bottom, from_left};
use crate::text::row;

/// Each tab from the left of `room`, lit under the pointer; `(label, target, held)`.
pub fn underlined_tabs<A: App>(
    ctx: &mut Ctx<'_, A>,
    room: &mut Rect,
    tabs: Vec<(String, A::Target, bool)>,
) {
    let (pad, rule) = (ctx.tokens.sm, ctx.tokens.hairline * 2.0);
    for (label, target, held) in tabs {
        let role = if held { Role::Text } else { Role::Faint };
        let style = ctx.styles.tab(role);
        let wide = ctx.measure(&label, &style) + pad * 2.0;
        let slot = from_left(room, wide, ctx.tokens.xs);
        if ctx.interact(slot, target) && !held {
            ctx.quad(slot, ctx.styles.glass_hover());
        }
        if held {
            let mut below = slot;
            let under = from_bottom(&mut below, rule, 0.0);
            ctx.quad(under, ctx.styles.color(Role::Accent));
        }
        row(ctx, slot, pad, &label, style);
    }
}
