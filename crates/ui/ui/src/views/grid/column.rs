//! The rows in sight drawn down the column, the row held on its faint ground.

use groove_gfx::Rect;
use groove_ui_kit::shape::{Panel, band, ruled};

use super::{Blocks, Grid, Held, Sight};
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::session::agent_pane::parts::cell;
use crate::views::session::cards;

/// Where a top-read grid keeps its room, its scroll from the top and its held row.
pub(crate) struct Kept {
    pub laid: fn(&mut Hits) -> &mut Laid,
    pub scroller: Scroller,
    pub top: f32,
    pub held: Option<Held>,
}

/// The grid built at the room's width, its rows in sight drawn.
pub(crate) fn shown<B: Blocks>(
    ctx: &mut Ctx,
    area: Rect,
    (grid, kept): (impl FnOnce(usize) -> Grid<B>, Kept),
    draw: impl FnMut(&mut Ctx, Rect, &B::Line),
) {
    let body = cards::room(ctx, area);
    let cols = (body.w / cell(ctx)).max(0.0) as usize;
    let grid = grid(cols);
    {
        let laid = (kept.laid)(ctx.app.hits);
        (laid.room, laid.cols) = (body, cols);
    }
    let sight = Sight {
        rows: grid.len(),
        line: ctx.tokens.line,
        room: body.h,
    };
    ctx.app.hits.scrolls(kept.scroller, sight.extent());
    let scroll = sight.ended(kept.top);
    let held = kept.held.and_then(|one| grid.row_of(one));
    let rows = grid.rows(sight.seen(scroll));
    ctx.clipped(area, |ctx| {
        column(ctx, (body, sight, scroll), held, rows, draw)
    });
}

pub(crate) fn column<L>(
    ctx: &mut Ctx,
    (body, sight, scroll): (Rect, Sight, f32),
    held: Option<usize>,
    rows: Vec<(usize, L)>,
    mut draw: impl FnMut(&mut Ctx, Rect, &L),
) {
    if let Some(at) = held {
        here(ctx, band(body, sight.y(at, scroll), sight.line));
    }
    for (at, one) in rows {
        draw(ctx, band(body, sight.y(at, scroll), sight.line), &one);
    }
}

/// The held row's faint ground and rule.
pub(crate) fn here(ctx: &mut Ctx, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
    ruled(ctx, line, ctx.styles.here());
}
