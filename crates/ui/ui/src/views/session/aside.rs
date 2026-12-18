//! The sidebar, one for every mode: its pane, a head that folds it, the body on the grid,
//! and one scrollbar over it.

mod pane;
pub(crate) mod rows;

#[cfg(test)]
pub(crate) use pane::held;
pub(crate) use pane::{AsidePane, AsideUi, Side, chosen_row, scroller, side};

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::widgets::{Heading, Pane, flat_row, flowed, scrollbar, status_line};

use super::{files, graphs, resources};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open, rect: Rect) {
    let focused = ui.focus == crate::Focus::Sidebar;
    let mut room = Pane::new().edged(focused).draw(ctx, rect).room;
    let foot = status_line(ctx, &mut room);
    let row = flat_row(ctx, foot, Target::AsideFold, false);
    head(ctx, (app, ui), open, row);
    body(ctx, (app, ui), open, room);
}

/// The head's words for the mode shown.
fn head(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, row: Rect) {
    match side(app, ui) {
        Side::Changed => files::moded::head(ctx, app, row),
        Side::Browsed => files::moded::browsed::head(ctx, app, row),
        Side::Kinds => resources::moded::aside::head(ctx, app, row),
        Side::Agent => Heading::new("agent").fold(true).draw(ctx, row),
        Side::Forge => Heading::new("mr").fold(true).draw(ctx, row),
        Side::Graphs => graphs::aside::head(ctx, app, row),
        Side::Overview => Heading::new(crate::about::about(app, open).name())
            .fold(true)
            .draw(ctx, row),
    }
}

/// The body on the grid; the Graphs' own flow until their rework.
fn body(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, room: Rect) {
    let side = side(app, ui);
    if side == Side::Changed {
        ctx.hit(room, Target::Listing);
    }
    let (which, extent) = match side {
        Side::Graphs => {
            let inside = room.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
            let draw = |ctx: &mut Ctx, at: &mut Rect| graphs::aside::body(ctx, (app, ui), open, at);
            let extent = flowed(ctx, inside, ui.offset(Scroller::Aside), draw);
            ctx.app.hits.scrolls(Scroller::Aside, extent);
            (Scroller::Aside, extent)
        }
        _ => {
            _ = crate::views::grid::drawn::<AsidePane>(ctx, app, ui, room);
            let which = scroller(side);
            (which, ctx.app.hits.extent(which))
        }
    };
    if let Some(track) = scrollbar(ctx, room, (ui.offset(which), extent)) {
        ctx.hit(track, Target::Thumb(which));
    }
}
