//! One row drawn on its cells: its ground, its spans from the left, its end against the right.

use groove_gfx::Rect;
use groove_ui_kit::base::ground::Ground as Solid;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::motion::turn as turn_of;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, ground, square, strip, underline};
use groove_ui_kit::text::row as text_row;
use groove_ui_kit::widgets::{caret_bar, flat_row, glass_hoverable, turned};

use super::row::{Face, Ground, Row, Span};
use super::rule::cut_end;
use crate::components::cells::{cell, cells, sized};
use crate::ctx::Ctx;
use crate::hit::Target;

pub(crate) fn paint(ctx: &mut Ctx, line: Rect, row: &Row) {
    let cell = cell(ctx);
    let ground = sized(line, cell, (row.inset, usize::MAX / 2));
    grounded(ctx, ground, row.ground);
    if let Some(target) = &row.target {
        flat_row(ctx, line, target.clone(), false);
    }
    let cols = (line.w / cell).floor() as usize;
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
    let mut spans: Vec<_> = placed(&row.spans, (0, room)).collect();
    spans.extend(placed(end, (from, cols)));
    hit(ctx, (line, cell), &spans);
    for (at, wide, span) in spans {
        spanned(ctx, sized(line, cell, (at, wide)), (wide, span));
    }
    if let Some(at) = row.caret {
        let x = sized(line, cell, (at, 0)).x;
        caret_bar(ctx, x, line, ctx.styles.color(Role::Accent));
    }
    dropped(ctx, line, row.drop);
}

/// Each span's first cell and its cells from cell `at`, cut at cell `room`.
fn placed<'r, 'a>(
    spans: &'r [Span<'a>],
    (mut at, room): (usize, usize),
) -> impl Iterator<Item = (usize, usize, &'r Span<'a>)> {
    spans.iter().filter_map(move |span| {
        let (from, wide) = (at, span.width().min(room.saturating_sub(at)));
        at += wide;
        (wide > 0).then_some((from, wide, span))
    })
}

/// One hit for each run of spans on the same target, lit under the pointer where they are.
fn hit(ctx: &mut Ctx, (line, cell): (Rect, f32), spans: &[(usize, usize, &Span)]) {
    let mut runs: Vec<(usize, usize, &Span)> = Vec::new();
    for &(at, wide, span) in spans.iter().filter(|one| one.2.target.is_some()) {
        match runs.last_mut() {
            Some((_, to, first)) if *to == at && first.target == span.target => *to += wide,
            _ => runs.push((at, at + wide, span)),
        }
    }
    for (from, to, first) in runs {
        let (rect, target) = (sized(line, cell, (from, to - from)), first.target.clone());
        match (first.lit, target) {
            (true, Some(target)) => _ = glass_hoverable(ctx, rect, target),
            (false, Some(target)) => ctx.hit(rect, target),
            _ => {}
        }
    }
}

/// `span` on its `wide` cells, cut to them.
fn spanned(ctx: &mut Ctx, rect: Rect, (wide, span): (usize, &Span)) {
    if let Some(bar) = span.bar {
        bar.draw(ctx, rect);
    } else if let Some((mark, turn)) = span.mark {
        let turn = match mark {
            Mark::Busy => turn_of(ctx.tick),
            _ => turn,
        };
        let size = ctx.tokens.icon.min(rect.h);
        turned(ctx, square(rect, size), mark, turn, span.role);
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
            Face::Link => ctx.styles.thin(span.role),
        };
        if span.face == Face::Link {
            underline(ctx, rect, style.size, ctx.styles.color(span.role));
        }
        match span.width() > wide {
            true => text_row(ctx, rect, 0.0, &cut_end(&span.text, wide), style),
            false => text_row(ctx, rect, 0.0, &span.text, style),
        }
    }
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
        Ground::Deep => ctx.styles.deep(),
        Ground::Tint(role) => ctx.styles.band_tint(role),
        Ground::Quote => {
            let edge = strip(line, 0.0, ctx.tokens.hairline * 2.0);
            return Panel::default()
                .ground(ctx.styles.color(Role::Ghost))
                .draw(ctx, edge);
        }
        Ground::Boxed(wide) => {
            let boxed = cells(ctx, line, (0, wide));
            let panel = Panel::default().ground(ctx.styles.deep());
            return panel.border(ctx.styles.panel_edge()).draw(ctx, boxed);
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
