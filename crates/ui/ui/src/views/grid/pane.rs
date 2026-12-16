//! A pane of the grid: what a view gives it, what it keeps between frames, how it is drawn.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::Timestamp;
use groove_ui_kit::shape::band;

use super::paint::paint;
use super::row::{Row, RowKey};
use super::{Blocks, Grid, Sight, here};
use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::session::cards;

/// Where a pane stands: the row the keys hold, and how far it is scrolled from the top.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Place {
    pub held: Option<RowKey>,
    pub top: f32,
}

/// What a view gives its pane: its rows at a width, where it keeps its place and its room.
pub(crate) trait Pane {
    type Blocks<'a>: Blocks<Line = Row<'a>>;
    const SCROLLER: Scroller;
    fn grid<'a>(
        app: &'a AppState,
        ui: &'a Ui,
        at: (usize, Timestamp),
    ) -> Option<Grid<Self::Blocks<'a>>>;
    fn place(ui: &Ui) -> &Place;
    fn place_mut(ui: &mut Ui) -> &mut Place;
    fn laid(hits: &Hits) -> &Laid;
    fn laid_mut(hits: &mut Hits) -> &mut Laid;
    /// The letter keys every row of the pane answers.
    fn acts(_app: &AppState, _ui: &Ui) -> Vec<(char, crate::hit::Target)> {
        Vec::new()
    }
}

/// The pane's rows in sight at its scroll, the held row on its band.
pub(crate) fn drawn<P: Pane>(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let body = cards::room(ctx, area);
    let cols = (body.w / cell(ctx)).max(0.0) as usize;
    {
        let laid = P::laid_mut(ctx.app.hits);
        (laid.room, laid.cols) = (body, cols);
    }
    let Some(grid) = P::grid(app, ui, (cols, ctx.now)) else {
        return;
    };
    let sight = Sight {
        rows: grid.len(),
        line: ctx.tokens.line,
        room: body.h,
    };
    ctx.app.hits.scrolls(P::SCROLLER, sight.extent());
    let place = P::place(ui);
    let scroll = sight.ended(place.top);
    let held = place.held.and_then(|one| grid.find(one));
    let rows = grid.rows(sight.seen(scroll));
    ctx.clipped(area, |ctx| {
        if let Some(at) = held {
            here(ctx, band(body, sight.y(at, scroll), sight.line));
        }
        for (at, one) in &rows {
            paint(ctx, band(body, sight.y(*at, scroll), sight.line), one);
        }
    });
}
