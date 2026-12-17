//! A pane of the grid: what a view gives it, what it keeps between frames, how it is drawn.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::Timestamp;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::band;

use super::paint::paint;
use super::row::{Row, RowKey};
use super::{Blocks, Grid, Sight, here};
use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::session::cards;

/// Where a pane stands: the row held, its scroll from the top, or from the end if `ENDED`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Place {
    pub held: Option<RowKey>,
    pub scroll: f32,
}

/// What a view gives its pane: its rows at a width, where it keeps its place and its room.
pub(crate) trait Pane {
    type Blocks<'a>: Blocks<Line = Row<'a>>;
    const SCROLLER: Scroller;
    /// Whether it rests on its last row, its scroll kept from the end.
    const ENDED: bool = false;
    fn grid<'a>(
        app: &'a AppState,
        ui: &'a Ui,
        at: (usize, Timestamp),
    ) -> Option<Grid<Self::Blocks<'a>>>;
    fn place(ui: &Ui) -> &Place;
    fn place_mut(ui: &mut Ui) -> &mut Place;
    fn laid(hits: &Hits) -> &Laid;
    fn laid_mut(hits: &mut Hits) -> &mut Laid;
    /// Where its rows stand in `area`.
    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        cards::room(ctx, area)
    }
    /// The letter keys every row of the pane answers.
    fn acts(_app: &AppState, _ui: &Ui) -> Vec<(char, crate::hit::Target)> {
        Vec::new()
    }
}

/// The pane's rows in sight at its scroll, the held row on its band; the grid and its sight.
pub(crate) fn drawn<'a, P: Pane>(
    ctx: &mut Ctx,
    app: &'a AppState,
    ui: &'a Ui,
    area: Rect,
) -> Option<(Grid<P::Blocks<'a>>, Sight)> {
    let body = P::room(ctx, area);
    let cols = (body.w / cell(ctx)).max(0.0) as usize;
    {
        let laid = P::laid_mut(ctx.app.hits);
        (laid.room, laid.cols) = (body, cols);
    }
    let grid = P::grid(app, ui, (cols, ctx.now))?;
    let sight = Sight {
        rows: grid.len(),
        line: ctx.tokens.line,
        room: body.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    ctx.app.hits.scrolls(P::SCROLLER, sight.extent());
    let place = P::place(ui);
    let scroll = scrolled::<P>(sight, place.scroll);
    let held = place.held.and_then(|one| grid.find(one));
    let [_, under] = column_in(area, [Spec::default().height(sight.head()), Spec::fill()]);
    let laid = |ctx: &mut Ctx, rows: &[(usize, Row)]| {
        for (at, one) in rows {
            let line = band(body, sight.y(*at, scroll), sight.line);
            if held == Some(*at) {
                here(ctx, line);
            }
            paint(ctx, line, one);
        }
    };
    let rows = grid.rows(sight.seen(scroll));
    ctx.clipped(under, |ctx| laid(ctx, &rows));
    let pinned = grid.rows(0..grid.pinned);
    ctx.clipped(area, |ctx| laid(ctx, &pinned));
    Some((grid, sight))
}

/// The scroll from the end a place keeps as `kept`.
pub(crate) fn scrolled<P: Pane>(sight: Sight, kept: f32) -> f32 {
    match P::ENDED {
        true => kept.min(sight.extent()),
        false => sight.ended(kept),
    }
}

/// The scroll a place keeps for `scroll` from the end.
pub(crate) fn kept<P: Pane>(sight: Sight, scroll: f32) -> f32 {
    match P::ENDED {
        true => scroll,
        false => sight.extent() - scroll,
    }
}
