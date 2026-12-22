//! The Kubernetes list as a pane of the grid.

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::grid::Listed;
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Grid, Pane, Place};
use crate::hit::{Hits, Scroller, Target, chat::Laid};

pub(crate) struct ListPane;

impl Pane for ListPane {
    type Blocks<'a> = Listed<'a>;
    const SCROLLER: Scroller = Scroller::Resources;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Table);
    const COLUMNS: bool = true;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Listed<'a>>> {
        super::grid_of(app, ui, cols)
    }

    fn place(ui: &Ui) -> &Place {
        &ui.session.resources.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.session.resources.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.listed()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.listed_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn marks(_app: &AppState, ui: &Ui) -> Marks {
        let asked = match ui.asking() {
            Some(crate::Asking::Row(written)) => Some(Target::ResourceRow(written.uid.clone())),
            _ => None,
        };
        Marks {
            asked,
            ..Marks::default()
        }
    }
}
