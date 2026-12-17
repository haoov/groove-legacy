//! A pane of the grid: what a view gives it, what it keeps between frames, how it is drawn.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::band;

use super::overlay::{self, Marks};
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
    type Blocks<'a>: Blocks;
    const SCROLLER: Scroller;
    /// Whether it rests on its last row, its scroll kept from the end.
    const ENDED: bool = false;
    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Self::Blocks<'a>>>;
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
    /// What its state marks over its rows.
    fn marks(_app: &AppState, _ui: &Ui) -> Marks {
        Marks::default()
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
    let grid = P::grid(app, ui, cols)?;
    let sight = Sight {
        rows: grid.len(),
        line: ctx.cell.height,
        room: body.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    ctx.app.hits.scrolls(P::SCROLLER, sight.extent());
    let place = P::place(ui);
    let scroll = scrolled::<P>(sight, place.scroll);
    let held = place.held.and_then(|one| grid.find(one));
    let marks = P::marks(app, ui);
    let stuck = grid.stuck(sight, scroll);
    let top = sight.head() + stuck.map_or(0.0, |_| sight.line);
    let [_, under] = column_in(area, [Spec::default().height(top), Spec::fill()]);
    let laid = |ctx: &mut Ctx, rows: Vec<(usize, &Row)>, at: Option<f32>| {
        for (row, one) in rows {
            let line = band(body, at.unwrap_or_else(|| sight.y(row, scroll)), sight.line);
            lay(ctx, line, (one, held == Some(row)), &marks);
        }
    };
    ctx.clipped(under, |ctx| laid(ctx, grid.rows(sight.seen(scroll)), None));
    ctx.clipped(area, |ctx| laid(ctx, grid.rows(0..grid.pinned), None));
    if let Some(head) = stuck {
        ctx.clipped(area, |ctx| {
            laid(ctx, grid.rows(head..head + 1), Some(sight.head()))
        });
    }
    Some((grid, sight))
}

/// One row on `line`: the overlay under it, the held band, the row, the overlay over it.
fn lay(ctx: &mut Ctx, line: Rect, (row, held): (&Row, bool), marks: &Marks) {
    overlay::under(ctx, line, (row, marks));
    if held {
        here(ctx, line);
    }
    paint(ctx, line, row);
    overlay::over(ctx, line, (row, marks));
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
