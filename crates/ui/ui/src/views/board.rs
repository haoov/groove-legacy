//! The board: a panel of glass over the session, one list at a time as a table.

mod acts;
mod columns;
mod grid;
mod keys;
mod rows;
mod state;

pub use acts::{Offered, menu, went};
pub use columns::label;
pub(crate) use grid::{BoardPane, hold, selected};
pub use rows::{Item, count, items};
pub use state::{BoardUi, Find};

use groove_controllers::AppState;
use groove_gfx::{Align, Edges};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::widgets::{Corner, Depth, Pane, Search, focus_ring, panel_at};

/// Which list the panel shows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum List {
    #[default]
    Next,
    Review,
}

impl List {
    pub const ALL: [List; 2] = [List::Next, List::Review];

    pub fn name(self) -> &'static str {
        match self {
            List::Next => "UP NEXT",
            List::Review => "REVIEW",
        }
    }

    /// The list beside this one, from the last back to the first.
    pub fn stepped(self, forward: bool) -> List {
        let at = List::ALL.iter().position(|one| *one == self).unwrap_or(0);
        let len = List::ALL.len();
        match forward {
            true => List::ALL[(at + 1) % len],
            false => List::ALL[(at + len - 1) % len],
        }
    }
}

/// The panel centred on the window, a margin around it: the find row over the list shown.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    if !ui.board.open {
        return;
    }
    let margin = ctx.tokens.modal_top / 2.0;
    let place = ctx.window.pad(Edges::all(margin));
    let wide = place.w.min(ctx.tokens.board);
    let place = place.align((wide, place.h), Align::Center, Align::Start);
    groove_ui_kit::widgets::dimmed(ctx, false);
    let pane = Pane::new().depth(Depth::Floating);
    let corner = (place.x, place.y);
    let paned = panel_at(ctx, corner, Corner::TopLeft, (place.w, place.h), pane);
    ctx.hit(paned.rect, Target::BoardPanel);
    focus_ring(ctx, paned.rect);
    let mut column = paned.room.pad(Edges::all(ctx.tokens.sm));
    if let Some(find) = &*ui.board.find {
        let search = Search::new(find.query.typing(), Target::BoardFind, find.typing).hint("title");
        let total = count(app, ui.board.list);
        let said = format!("{} of {total}", items(app, ui).len());
        crate::views::session::diff::finder::row_over(ctx, &mut column, search, Some(&said));
    }
    _ = crate::grid::drawn::<BoardPane>(ctx, app, ui, column);
}
