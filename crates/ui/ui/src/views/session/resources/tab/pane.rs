//! The open object's views drawn on rows, Describe and Schema, as a pane of the grid.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{Described, Timestamp};

use super::super::ObjectView;
use super::{describe, schema};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::grid::{self, Blocks, Grid, Pane, Place, Row};

pub(crate) struct ObjectPane;

/// The view's rows, a block each under its key.
pub(crate) struct Sheet<'a> {
    blocks: Vec<(u64, Vec<Row<'a>>)>,
}

impl<'a> Blocks for Sheet<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        self.blocks[at].1.clone()
    }

    fn size(&self, at: usize) -> usize {
        self.blocks[at].1.len()
    }

    fn key(&self, at: usize) -> u64 {
        self.blocks[at].0
    }
}

/// Whether `view` is drawn on rows: Describe, Schema, or Resources on anything but an Application.
pub(super) fn gridded(view: ObjectView, object: &Described) -> bool {
    match view {
        ObjectView::Describe | ObjectView::Schema => true,
        ObjectView::Resources => object.app.is_none(),
        _ => false,
    }
}

impl Pane for ObjectPane {
    type Blocks<'a> = Sheet<'a>;
    const SCROLLER: Scroller = Scroller::Resources;

    fn grid<'a>(
        app: &'a AppState,
        ui: &'a Ui,
        (cols, now): (usize, Timestamp),
    ) -> Option<Grid<Sheet<'a>>> {
        let tab = ui.session.resources.tab()?;
        let object = tab.link.read(app)?;
        let blocks = match ui.session.object_view().unwrap_or(tab.view) {
            ObjectView::Schema => schema::blocks(app, tab, cols),
            view if gridded(view, object) => describe::blocks(app, (tab, object), (cols, now)),
            _ => return None,
        };
        let sheet = Sheet { blocks };
        let starts = Rc::new(grid::count(&sheet));
        Some(Grid::new(sheet, starts))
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
