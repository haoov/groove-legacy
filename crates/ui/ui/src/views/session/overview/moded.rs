//! The Overview mode: the session's head, its task, its plan, then its repos, on a grid.

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::{drawn, grid};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, Target};
use crate::views::grid::{Kept, shown};

pub mod aside;

/// The Overview's rows in sight at the scroll, from the top of the pane.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(open) = app.session.selected() else {
        return;
    };
    let kept = Kept {
        laid: Hits::overview_mut,
        scroller: Scroller::Overview,
        top: ui.session.overview,
        held: ui.session.overview_ui.held,
    };
    ctx.hit(area, Target::Overview);
    let grid = |cols| grid::of(app, ui, open, cols);
    let draw =
        |ctx: &mut Ctx, line: Rect, row: &grid::Row| drawn::draw(ctx, (app, open), line, row);
    shown(ctx, area, (grid, kept), draw);
}
