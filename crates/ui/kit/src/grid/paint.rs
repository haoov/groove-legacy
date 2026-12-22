//! One row drawn on its cells: its ground, its spans from the left, its end against the right.

use std::borrow::Cow;

use crate::base::mark::Mark;
use crate::base::motion::turn as turn_of;
use crate::base::style::Role;
use crate::shape::{Panel, square, strip, underline};
use crate::text::row as text_row;
use crate::widgets::{caret_bar, flat_row, glass_hoverable, text_band, turned};
use groove_gfx::Rect;

use super::cells::{cell, cells, sized};
use super::row::{Face, Ground, Row, Span};
use super::rule::{cut, cut_end};
use crate::base::ctx::{App, Ctx};

pub fn paint<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, row: &Row<A::Target>) {
    painted(ctx, (line, line), row);
}

/// The row on `line`, its target reaching over `whole`, the rows it heads.
pub fn painted<A: App>(ctx: &mut Ctx<'_, A>, (line, whole): (Rect, Rect), row: &Row<A::Target>) {
    let cell = cell(ctx);
    let ground = sized(line, cell, (row.inset, usize::MAX / 2));
    grounded(ctx, ground, row.ground);
    if let Some(target) = &row.target {
        flat_row(ctx, whole, target.clone(), false);
    }
    if let Some((from, to)) = row.selected {
        let color = ctx.styles.selection();
        text_band(ctx, line, (from as f32 * cell, to as f32 * cell), color);
    }
    let cols = (line.w / cell).floor() as usize;
    let end = match &row.hovered {
        Some(hovered) if over(ctx, row) => hovered,
        _ => &row.end,
    };
    let (said, end) = (told(ctx, &row.spans), told(ctx, end));
    let wide: usize = end.iter().map(Span::width).sum();
    let from = cols.saturating_sub(wide);
    let room = if end.is_empty() {
        cols
    } else {
        from.saturating_sub(1)
    };
    let mut spans: Vec<_> = placed(&said, (0, room)).collect();
    spans.extend(placed(&end, (from, cols)));
    hit(ctx, (line, cell), &spans);
    for (at, wide, span) in spans {
        spanned(ctx, sized(line, cell, (at, wide)), (wide, span));
    }
    match row.caret {
        Some(at) if row.block => super::overlay::block(ctx, line, row, at),
        Some(at) => {
            let x = sized(line, cell, (at, 0)).x;
            caret_bar(ctx, x, line, ctx.styles.color(Role::Accent));
        }
        None => {}
    }
}

/// `spans` with each age written now, the earliest turn kept for the redraw.
fn told<'r, 'a, A: App>(
    ctx: &mut Ctx<'_, A>,
    spans: &'r [Span<'a, A::Target>],
) -> Cow<'r, [Span<'a, A::Target>]> {
    let now = ctx.now;
    let turn = spans
        .iter()
        .filter_map(|one| Some(one.since?.turn(now)))
        .min();
    match turn {
        Some(at) => {
            ctx.app.turns(at);
            spans.iter().map(|one| one.told(now)).collect()
        }
        None => Cow::Borrowed(spans),
    }
}

/// Each span's first cell and its cells from cell `at`, cut at cell `room`.
fn placed<'r, 'a, T: Clone>(
    spans: &'r [Span<'a, T>],
    (mut at, room): (usize, usize),
) -> impl Iterator<Item = (usize, usize, &'r Span<'a, T>)> {
    spans.iter().filter_map(move |span| {
        let (from, wide) = (at, span.width().min(room.saturating_sub(at)));
        at += wide;
        (wide > 0).then_some((from, wide, span))
    })
}

/// One hit for each run of spans on the same target, lit under the pointer where they are.
fn hit<A: App>(
    ctx: &mut Ctx<'_, A>,
    (line, cell): (Rect, f32),
    spans: &[(usize, usize, &Span<A::Target>)],
) {
    let mut runs: Vec<(usize, usize, &Span<A::Target>)> = Vec::new();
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

/// `span` on its ground and its `wide` cells, cut to them.
fn spanned<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, (wide, span): (usize, &Span<A::Target>)) {
    grounded(ctx, rect, span.ground);
    if let Some(bar) = span.bar {
        bar.draw(ctx, rect);
    } else if let Some((mark, turn)) = span.mark {
        let turn = match mark {
            Mark::Busy => turn_of(ctx.tick),
            _ => turn,
        };
        let size = ctx.tokens.icon.min(rect.h);
        turned(ctx, square(rect, size), mark, turn, span.ink.role());
    } else if !span.text.trim().is_empty() {
        let style = match span.face {
            Face::Thin => ctx.styles.thin(span.ink.role()),
            Face::Named => ctx.styles.body(span.ink.role()),
            Face::Strong => ctx
                .styles
                .emphasised(ctx.styles.thin(span.ink.role()), true, false),
            Face::Em => ctx
                .styles
                .emphasised(ctx.styles.thin(span.ink.role()), false, true),
            Face::Code => ctx.styles.prose_code(span.ink.role()),
            Face::Link => ctx.styles.thin(span.ink.role()),
        };
        let mut style = match span.ink {
            super::ink::Ink::Capture(capture) => ctx.styles.captured(capture),
            _ => style,
        };
        if let Ground::Solid(_) = span.ground {
            style.color = ctx.styles.deep();
        }
        if span.face == Face::Link {
            underline(ctx, rect, style.size, ctx.styles.color(span.ink.role()));
        }
        match (span.width() > wide, span.kept) {
            (false, _) => text_row(ctx, rect, 0.0, &span.text, style),
            (true, true) => text_row(ctx, rect, 0.0, &cut_end(&span.text, wide), style),
            (true, false) => text_row(ctx, rect, 0.0, &cut(&span.text, wide), style),
        }
    }
}

/// Whether the pointer stands on the row or on one of its spans.
fn over<A: App>(ctx: &Ctx<'_, A>, row: &Row<A::Target>) -> bool {
    let Some(hover) = ctx.hover() else {
        return false;
    };
    let on = |target: &Option<A::Target>| target.as_ref() == Some(hover);
    let spans = row.spans.iter().chain(&row.end);
    let hovered = row.hovered.iter().flatten();
    on(&row.target) || spans.chain(hovered).any(|one| on(&one.target))
}

pub(super) fn grounded<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, kind: Ground) {
    let color = match kind {
        Ground::Plain => return,
        Ground::Chosen(role) => ctx.styles.tab_tint(role),
        Ground::Solid(role) => ctx.styles.color(role),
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
