//! The sidebar, one for every mode: its pane, a head that folds it, the body on the grid,
//! and one scrollbar over it.

mod pane;
pub(crate) mod rows;

#[cfg(test)]
pub(crate) use pane::held;
pub(crate) use pane::{AsidePane, AsideUi, Side, chosen_row, scroller, side};

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_ui_kit::widgets::{Heading, Pane, flat_row, scrollbar, status_line};

use super::{files, resources};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open, rect: Rect) {
    let focused = ui.focus == crate::Focus::Sidebar;
    let mut room = Pane::new().edged(focused).draw(ctx, rect).room;
    let foot = status_line(ctx, &mut room);
    let row = flat_row(ctx, foot, Target::AsideFold, false);
    head(ctx, (app, ui), open, row);
    body(ctx, (app, ui), room);
}

/// The head's words for the mode shown.
fn head(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, row: Rect) {
    match side(app, ui) {
        Side::Changed => files::moded::head(ctx, (app, ui), row),
        Side::Browsed => files::moded::browsed::head(ctx, app, row),
        Side::Kinds => resources::moded::aside::head(ctx, app, row),
        Side::Agent => Heading::new("agent").fold(true).draw(ctx, row),
        Side::Forge => Heading::new("mr").fold(true).draw(ctx, row),
        Side::Overview => Heading::new(crate::about::about(app, open).name())
            .fold(true)
            .draw(ctx, row),
    }
}

/// The body on the grid.
fn body(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), room: Rect) {
    let side = side(app, ui);
    if side == Side::Changed {
        ctx.hit(room, Target::Listing);
    }
    _ = crate::grid::drawn::<AsidePane>(ctx, app, ui, room);
    let which = scroller(side);
    let extent = ctx.app.hits.extent(which);
    if let Some(track) = scrollbar(ctx, room, (ui.offset(which), extent)) {
        ctx.hit(track, Target::Thumb(which));
    }
}
