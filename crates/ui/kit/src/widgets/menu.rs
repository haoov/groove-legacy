//! The glass a menu's rows stand on.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};

/// A menu's pane of glass over `rect`, ringed by the panels' hairline.
pub fn menu_pane<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    crate::widgets::Pane::new()
        .depth(crate::widgets::Depth::Floating)
        .draw(ctx, rect);
    let (edge, round) = (ctx.styles.panel_edge(), ctx.tokens.glass_round);
    ctx.ring(rect, edge, round, ctx.tokens.hairline);
}
