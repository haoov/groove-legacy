//! One row drawn on its cells: its ground, its spans from the left, its end against the right.

use groove_gfx::Rect;
use groove_ui_kit::base::ground::Ground as Solid;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, ground, square, strip};
use groove_ui_kit::text::row as text_row;
use groove_ui_kit::widgets::{caret_bar, flat_row, icon};

use super::row::{Face, Ground, Row, Span};
use super::rule::cut_end;
use crate::components::cells::{cell, cells};
use crate::ctx::Ctx;
use crate::hit::Target;

pub(crate) fn paint(ctx: &mut Ctx, line: Rect, row: &Row) {
    grounded(ctx, line, row.ground);
    if let Some(target) = &row.target {
        flat_row(ctx, line, target.clone(), false);
    }
    let cols = (line.w / cell(ctx)).floor() as usize;
    let end = match &row.hovered {
        Some(hovered) if over(ctx, row) => hovered,
        _ => &row.end,
    };
    let wide: usize = end.iter().map(Span::width).sum();
    let from = cols.saturating_sub(wide);
    let room = if end.is_empty() {
        cols
    } else {
        from.saturating_sub(1)
    };
    let mut at = 0;
    for span in &row.spans {
        at = spanned(ctx, line, (at, room), span);
    }
    let mut at = from;
    for span in end {
        at = spanned(ctx, line, (at, cols), span);
    }
    if let Some(at) = row.caret {
        let x = cells(ctx, line, (at, 0)).x;
        caret_bar(ctx, x, line, ctx.styles.color(Role::Accent));
    }
    dropped(ctx, line, row.drop);
}

/// `span` from cell `at`, cut at cell `room`; returns the cell after it.
fn spanned(ctx: &mut Ctx, line: Rect, (at, room): (usize, usize), span: &Span) -> usize {
    let left = room.saturating_sub(at);
    if left == 0 {
        return at;
    }
    let wide = span.width().min(left);
    let rect = cells(ctx, line, (at, wide));
    if let Some(target) = &span.target {
        ctx.hit(rect, target.clone());
    }
    if let Some(mark) = span.mark {
        let size = ctx.tokens.icon.min(rect.h);
        icon(ctx, square(rect, size), mark, span.role);
    } else if !span.text.trim().is_empty() {
        let style = match span.face {
            Face::Thin => ctx.styles.thin(span.role),
            Face::Named => ctx.styles.body(span.role),
            Face::Strong => ctx
                .styles
                .emphasised(ctx.styles.thin(span.role), true, false),
            Face::Em => ctx
                .styles
                .emphasised(ctx.styles.thin(span.role), false, true),
            Face::Code => ctx.styles.prose_code(span.role),
        };
        match span.width() > left {
            true => text_row(ctx, rect, 0.0, &cut_end(&span.text, left), style),
            false => text_row(ctx, rect, 0.0, &span.text, style),
        }
    }
    at + wide
}

/// Whether the pointer stands on the row or on one of its spans.
fn over(ctx: &Ctx, row: &Row) -> bool {
    let Some(hover) = ctx.hover() else {
        return false;
    };
    let on = |target: &Option<Target>| target.as_ref() == Some(hover);
    let spans = row.spans.iter().chain(&row.end);
    let hovered = row.hovered.iter().flatten();
    on(&row.target) || spans.chain(hovered).any(|one| on(&one.target))
}

fn grounded(ctx: &mut Ctx, line: Rect, kind: Ground) {
    let color = match kind {
        Ground::Plain => return,
        Ground::Well => ctx.styles.well(),
        Ground::Code => ctx.styles.prose_code_ground(),
        Ground::Quote => {
            let edge = strip(line, 0.0, ctx.tokens.hairline * 2.0);
            return Panel::default()
                .ground(ctx.styles.color(Role::Ghost))
                .draw(ctx, edge);
        }
    };
    Panel::default().ground(color).draw(ctx, line);
}

/// The rule where a carried row would land, over or under the row.
fn dropped(ctx: &mut Ctx, line: Rect, (above, below): (bool, bool)) {
    let thick = ctx.tokens.hairline * 2.0;
    let solid = Solid::Solid(Role::Working);
    if above {
        ground(ctx, band(line, -thick / 2.0, thick), solid);
    }
    if below {
        ground(ctx, band(line, line.h - thick / 2.0, thick), solid);
    }
}
