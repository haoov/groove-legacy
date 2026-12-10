//! A row inset from its list's sides, on a rounded ground, as the rail draws its sessions.

use groove_gfx::{Color, Edges, Rect};

use crate::base::ctx::{App, Ctx};

/// `rect` whole, as a window of glass lays its rows edge to edge: the held ground when chosen,
/// a lighter one under the pointer, square. Returns the row.
pub fn flat_row<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, target: A::Target, chosen: bool) -> Rect {
    let on = ctx.interact(rect, target);
    let ground = match (chosen, on) {
        (true, _) => Some(ctx.chosen()),
        (false, true) => Some(ctx.styles.glass_hover()),
        (false, false) => None,
    };
    if let Some(color) = ground {
        ctx.quad(rect, color);
    }
    rect
}

/// A thin ring in the accent around `rect`, the region that has the keys.
pub fn focus_ring<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    let color = ctx.styles.focus();
    ctx.ring(rect, color, ctx.tokens.glass_round, ctx.tokens.hairline);
}

/// The focus ring in a role's colour, for a field whose mode has one.
pub fn focus_ring_in<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, role: crate::base::style::Role) {
    let color = ctx.styles.color(role);
    ctx.ring(rect, color, ctx.tokens.glass_round, ctx.tokens.hairline);
}

/// `rect` whole on `color`, square: a flat row's tint.
pub fn flat_ground<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, color: Color) {
    ctx.quad(rect, color);
}

/// A list row's ground: the row whole, edge to edge and square, as the rail's rows are.
fn glass_row<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, color: Color) {
    ctx.quad(rect, color);
}

/// Registers `target` at `rect`, lit on a square ground while the pointer rests on it.
pub fn glass_hoverable<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, target: A::Target) -> bool {
    let on = ctx.interact(rect, target);
    if on {
        glass_lit(ctx, rect);
    }
    on
}

/// A row-high field, centred in `rect`: a hairline box with no ground of its own. Returns the field.
pub fn glass_field<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) -> Rect {
    let down = ((rect.h - ctx.tokens.row) / 2.0).max(0.0);
    let field = rect.pad(Edges::xy(ctx.tokens.sm, down));
    let color = ctx.styles.line();
    ctx.ring(field, color, ctx.tokens.round, ctx.tokens.hairline);
    field
}

/// A list row lit as the pointer lights it.
pub fn glass_lit<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    glass_row(ctx, rect, ctx.styles.glass_hover());
}

/// The row a list stands on, held on a square ground.
pub fn glass_chosen<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    let ground = ctx.chosen();
    glass_row(ctx, rect, ground);
}

/// One row's slice of a rounded box drawn row by row: rounded only where the box opens or closes.
pub fn rounded_slice<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    (top, bottom): (bool, bool),
    (ground, edge): (Color, Option<Color>),
) {
    let round = ctx.tokens.glass_round;
    let up = if top { 0.0 } else { round };
    let down = if bottom { 0.0 } else { round };
    let whole = Rect::new(rect.x, rect.y - up, rect.w, rect.h + up + down);
    ctx.clipped(rect, |ctx| {
        ctx.rounded(whole, ground, round);
        if let Some(edge) = edge {
            ctx.ring(whole, edge, round, ctx.tokens.hairline);
        }
    });
}
