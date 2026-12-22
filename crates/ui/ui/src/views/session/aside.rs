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
use groove_ui_kit::base::style::Role;
use groove_ui_kit::grid::status;
use groove_ui_kit::widgets::{Pane, scrollbar};

use super::{files, resources};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{Row, Span};
use crate::hit::Target;
use crate::views::session::status::tinted;

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open, rect: Rect) {
    let focused = ui.focus == crate::Focus::Sidebar;
    let mut room = Pane::new().edged(focused).draw(ctx, rect).room;
    let mut row = head(app, ui, open);
    row.target = Some(Target::AsideFold);
    if focused {
        tinted(&mut row, app, ui);
    }
    status(ctx, &mut room, row);
    body(ctx, (app, ui), room);
}

fn head(app: &AppState, ui: &Ui, open: &Open) -> Row<'static> {
    match side(app, ui) {
        Side::Changed => files::moded::head(app, ui),
        Side::Browsed => files::moded::browsed::head(app),
        Side::Kinds => resources::moded::aside::head(app),
        Side::Agent => headed("agent", None),
        Side::Forge => headed("mr", None),
        Side::Overview => headed(crate::about::about(app, open).name(), None),
    }
}

/// `▾ NAME · note`.
pub(crate) fn headed(name: &str, note: Option<String>) -> Row<'static> {
    let name = name.to_uppercase();
    let text = match note.filter(|one| !one.is_empty()) {
        Some(note) => format!("{name} \u{b7} {note}"),
        None => name,
    };
    Row::of(vec![
        Span::folded(true, Role::Faint),
        Span::gap(1),
        Span::named(text, Role::Faint),
    ])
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
