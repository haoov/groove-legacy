//! The panel a menu opens: a row per action, as wide as the widest of them.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::text::row;

/// How much room the rows need, padding at both ends included.
pub fn size<A: App>(ctx: &mut Ctx<'_, A>, labels: &[&str]) -> (f32, f32) {
    let style = ctx.styles.body(Role::Text);
    let widest = labels
        .iter()
        .map(|label| ctx.measure(label, &style))
        .fold(0.0, f32::max);
    let width = (widest + ctx.tokens.md * 2.0).max(ctx.tokens.menu);
    (width, ctx.tokens.row * labels.len() as f32)
}

/// How much room rows on glass need: the rows alone, edge to edge.
pub fn glass_size<A: App>(ctx: &mut Ctx<'_, A>, labels: &[&str]) -> (f32, f32) {
    let (wide, _) = size(ctx, labels);
    (wide, ctx.tokens.glass_row * labels.len() as f32)
}

/// A menu's pane of glass over `rect`, ringed by the panels' hairline.
pub fn menu_pane<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    crate::widgets::Pane::new()
        .depth(crate::widgets::Depth::Floating)
        .draw(ctx, rect);
    let (edge, round) = (ctx.styles.panel_edge(), ctx.tokens.glass_round);
    ctx.ring(rect, edge, round, ctx.tokens.hairline);
}

/// A menu row across the pane's whole width: held when chosen, lit under the pointer, rounded
/// where it meets the pane's top or bottom. Returns whether the pointer rests on it.
pub fn menu_row<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    target: A::Target,
    (chosen, ends): (bool, (bool, bool)),
) -> bool {
    let on = ctx.interact(line, target);
    let ground = match (on, chosen) {
        (true, _) => Some(ctx.styles.glass_hover()),
        (false, true) => Some(ctx.chosen()),
        (false, false) => None,
    };
    if let Some(ground) = ground {
        crate::widgets::rounded_slice(ctx, line, ends, (ground, None));
    }
    on
}

/// The rows on a pane of glass with its top-left at `at`, kept inside `within`, each in its role or the text's.
pub fn glass_menu<A: App>(
    ctx: &mut Ctx<'_, A>,
    at: (f32, f32),
    within: Rect,
    (labels, roles): (&[&str], &[Role]),
    target: impl Fn(usize) -> A::Target,
) {
    let (width, tall) = glass_size(ctx, labels);
    let pane = crate::shape::kept_in(at, (width, tall), within);
    menu_pane(ctx, pane);
    let high = ctx.tokens.glass_row;
    let last = labels.len().saturating_sub(1);
    for (index, label) in labels.iter().enumerate() {
        let role = roles.get(index).copied().unwrap_or(Role::Text);
        let style = ctx.styles.body(role);
        let line = Rect::new(pane.x, pane.y + high * index as f32, pane.w, high);
        menu_row(
            ctx,
            line,
            target(index),
            (false, (index == 0, index == last)),
        );
        row(ctx, line, ctx.tokens.md, label, style);
    }
}
