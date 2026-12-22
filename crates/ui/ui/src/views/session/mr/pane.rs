//! FORGE as a pane of the grid.

use groove_controllers::AppState;

use super::grid::{self, Forge, Grid};
use crate::Ui;
use crate::grid::{Pane, Place};
use crate::hit::{Hits, Scroller, chat::Laid};

pub(crate) struct ForgePane;

impl Pane for ForgePane {
    type Blocks<'a> = Forge<'a>;
    const SCROLLER: Scroller = Scroller::Mr;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Forge);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<'a>> {
        grid::of(app, ui, cols)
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
