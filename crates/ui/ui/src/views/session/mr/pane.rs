//! FORGE as a pane of the grid.

use groove_controllers::AppState;
use groove_types::Timestamp;

use super::grid::{self, Forge, Grid};
use crate::Ui;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::grid::{Pane, Place};

pub(crate) struct ForgePane;

impl Pane for ForgePane {
    type Blocks<'a> = Forge<'a>;
    const SCROLLER: Scroller = Scroller::Mr;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, at: (usize, Timestamp)) -> Option<Grid<'a>> {
        grid::of(app, ui, at)
    }

    fn place(ui: &Ui) -> &Place {
        &ui.session.forge.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.session.forge.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.forge()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.forge_mut()
    }
}
