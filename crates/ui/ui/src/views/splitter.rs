//! The column boundaries, drawn by nothing, there for the pointer to find.

use groove_gfx::Rect;

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::layout::Edge;

/// A grab band over each boundary the surface shows, above whatever drew there.
/// With the rail folded the middle, or the board, runs across the rail's column: no rail edge.
pub fn draw(ctx: &mut Ctx, stowed: bool) {
    for edge in &[Edge::Rail, Edge::Manual, Edge::Aside] {
        if stowed && *edge == Edge::Rail {
            continue;
        }
        let Some(band) = band(ctx, *edge) else {
            continue;
        };
        ctx.hit(band, Target::Split(*edge));
    }
}

/// The band to grab a boundary by, or nothing when its column is folded.
fn band(ctx: &Ctx, edge: Edge) -> Option<Rect> {
    let (grab, window) = (ctx.tokens.grab, ctx.window);
    let upright = |x: f32| groove_ui_kit::shape::strip(window, x - grab / 2.0, grab);
    let aside = ctx.app.layout.sidebar;
    match edge {
        // Each band stands on the border the user sees, not the gap's far side.
        Edge::Rail => Some(upright(ctx.app.layout.sessions.right())),
        // On the sidebar's window's left border, as the rail's is on its windows' right one.
        Edge::Aside => (aside.h > ctx.tokens.bar).then(|| upright(aside.x)),
        Edge::Manual => {
            let manual = ctx.app.layout.manual;
            let open = manual.h >= ctx.app.layout.reach;
            open.then(|| groove_ui_kit::shape::band(manual, -grab / 2.0, grab))
        }
    }
}
