use groove_gfx::{Align, Color, Edges, Rect};

use crate::base::ctx::{App, Ctx};
use crate::base::ground::Ground;
use crate::base::mark::Mark;
use crate::base::style::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Solid,
    Glass,
}

/// A panel with its named corner at `at`, edged in `border`, inside the window.
pub fn panel_at<A: App>(
    ctx: &mut Ctx<'_, A>,
    at: (f32, f32),
    corner: Corner,
    size: (f32, f32),
    (border, panel): (Color, Material),
) -> Rect {
    let window = ctx.window;
    let (width, height) = size;
    let (x, y) = match corner {
        Corner::TopLeft => at,
        Corner::TopRight => (at.0 - width, at.1),
        Corner::BottomLeft => (at.0, at.1 - height),
        Corner::BottomRight => (at.0 - width, at.1 - height),
    };
    let rect = crate::shape::kept_in((x, y), (width, height), window);
    ctx.layer();
    made(ctx, rect, border, panel);
    rect
}

/// A box centred on the window, edged in `border`, on its own layer. Returns the box.
pub fn modal<A: App>(
    ctx: &mut Ctx<'_, A>,
    (width, height): (f32, f32),
    top: f32,
    (border, panel): (Color, Material),
) -> Rect {
    let window = ctx.window;
    dimmed(ctx, panel);
    let w = width.min(window.w - ctx.tokens.xl);
    let rect = Rect::new((window.w - w) / 2.0, top, w, height);
    made(ctx, rect, border, panel);
    rect
}

/// The window darkened under what floats over it, on a layer of its own.
pub fn dimmed<A: App>(ctx: &mut Ctx<'_, A>, panel: Material) {
    ctx.layer();
    match panel {
        Material::Solid => ctx.quad(ctx.window, ctx.styles.scrim()),
        Material::Glass => ctx.veil(ctx.styles.glass_dim()),
    }
}

fn made<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, border: Color, panel: Material) {
    match panel {
        Material::Solid => {
            lifted(ctx, rect);
            let band = ctx.styles.band();
            ctx.rounded_box(rect, band, border, ctx.tokens.round);
        }
        Material::Glass => {
            crate::widgets::Pane::new()
                .depth(crate::widgets::Depth::Floating)
                .draw(ctx, rect);
        }
    }
}

/// A panel's header band across `rect`, inside the panel's edge: rounded at the top and ruled
/// off under it, or rounded all round when the panel is folded to it alone.
pub fn panel_head<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, alone: bool) {
    let (edge, round) = (ctx.tokens.hairline, ctx.tokens.glass_round);
    let inside = Edges {
        bottom: if alone { edge } else { 0.0 },
        ..Edges::all(edge)
    };
    let band = rect.pad(inside);
    let color = ctx.styles.panel_head();
    ctx.rounded(band, color, (round - edge).max(0.0));
    if alone {
        return;
    }
    let lower = Rect::new(band.x, band.y + band.h / 2.0, band.w, band.h / 2.0);
    ctx.quad(lower, color);
    let rule = Rect::new(rect.x, rect.bottom() - edge, rect.w, edge);
    ctx.quad(rule, ctx.styles.line());
}

/// A pane of glass around `content`, `pad` wider on each side and as tall as a bar. Returns the pane.
pub fn glass_pill<A: App>(ctx: &mut Ctx<'_, A>, content: Rect, pad: f32) -> Rect {
    let tall = ctx.tokens.bar;
    let top = content.y + (content.h - tall) / 2.0;
    let pill = Rect::new(content.x - pad, top, content.w + pad * 2.0, tall);
    crate::widgets::Pane::new()
        .depth(crate::widgets::Depth::Floating)
        .draw(ctx, pill);
    pill
}

/// A round button made of glass, `mark` in its middle, the whole glass lit under the pointer.
pub fn glass_button<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    (mark, role): (Mark, Role),
    target: A::Target,
) -> bool {
    let size = rect.w.min(rect.h);
    let round = rect.align((size, size), Align::Center, Align::Center);
    let radius = size / 2.0;
    ctx.glass(round, radius, ctx.styles.glass());
    let on = ctx.interact(round, target);
    if on {
        ctx.rounded(round, ctx.styles.glass_hover(), radius);
    }
    let icon = ctx.tokens.icon;
    let at = round.align((icon, icon), Align::Center, Align::Center);
    let color = ctx.styles.color(role);
    ctx.icon(at, mark, 0, color);
    on
}

/// `rect` on `ground`, which glass drawn over it shows blurred.
pub fn ground_under<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, ground: Ground) {
    ctx.under(rect, ground.color(&ctx.styles));
}

/// The theme's hex lattice over `rect`, laid with its ground so that all else stands over it,
/// counted from the window's corner so it never moves. Nothing for a theme with none.
pub fn ground_lattice<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    let Some(color) = ctx.styles.lattice() else {
        return;
    };
    let shape = groove_gfx::Shape {
        lattice: (crate::base::tokens::HEX * ctx.tokens.scale).round(),
        stroke: ctx.tokens.hairline,
        ..groove_gfx::Shape::default()
    };
    ctx.under_shaped(rect, color, shape);
}

/// A soft shade under the box, dropped below it.
fn lifted<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect) {
    let blur = ctx.tokens.md;
    let shade = Rect::new(rect.x, rect.y + ctx.tokens.sm, rect.w, rect.h);
    let color = ctx.styles.shadow();
    ctx.shadow(shade, color, blur);
}

/// Which corner of the panel sits at the point it was opened from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
