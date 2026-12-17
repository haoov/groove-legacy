//! The open object described, as a pane of the grid.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::Timestamp;

use super::describe::{Sheet, grid_of};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::grid::{Grid, Pane, Place};

pub(crate) struct ObjectPane;

impl Pane for ObjectPane {
    type Blocks<'a> = Sheet<'a>;
    const SCROLLER: Scroller = Scroller::Resources;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, at: (usize, Timestamp)) -> Option<Grid<Sheet<'a>>> {
        grid_of(app, ui, at)
    }

    fn place(ui: &Ui) -> &Place {
        let held = &ui.session.resources;
        held.tab().map_or(&held.place, |one| &one.place)
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        let held = &mut ui.session.resources;
        match held.showing.filter(|at| *at < held.opened.len()) {
            Some(at) => &mut held.opened[at].place,
            None => &mut held.place,
        }
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.object()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.object_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }
}
