//! The open object's views drawn on rows, as a pane of the grid.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::Timestamp;

use super::super::ObjectView;
use super::{describe, managed, schema};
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

/// Whether `view` is drawn on rows.
pub(super) fn gridded(view: ObjectView) -> bool {
    matches!(
        view,
        ObjectView::Describe | ObjectView::Schema | ObjectView::Resources
    )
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
            ObjectView::Resources if object.app.is_some() => {
                managed::blocks(app, (ui, tab), (cols, now))
            }
            view if gridded(view) => describe::blocks(app, (tab, object), (cols, now)),
            _ => return None,
        };
        let pinned = match blocks.first() {
            Some((managed::HEAD, rows)) => rows.len(),
            _ => 0,
        };
        let sheet = Sheet { blocks };
        let starts = Rc::new(grid::count(&sheet));
        Some(Grid::new(sheet, starts).pinning(pinned))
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
