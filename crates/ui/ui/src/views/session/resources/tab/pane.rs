//! The open object's views drawn on rows, as a pane of the grid.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::super::ObjectView;
use super::super::opened::Opened;
use super::{describe, managed, schema};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::grid::overlay::Marks;
use crate::views::grid::{Blocks, Cached, Field, Grid, Pane, Place, Row, key_of};

pub(crate) struct ObjectPane;

type Sheets = Rc<Vec<(u64, Vec<Row<'static>>)>>;

/// The view's rows, a block each under its key, and the stamp they were laid for.
pub(crate) struct Sheet {
    blocks: Sheets,
    revision: u64,
}

impl Blocks for Sheet {
    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        self.blocks[at].1.clone()
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(self.blocks[at].1.len())
    }

    fn key(&self, at: usize) -> u64 {
        self.blocks[at].0
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// The blocks a tab laid last, under the stamp they stand for.
pub(crate) type Kept = Cached<Vec<(u64, Vec<Row<'static>>)>>;

/// The stamps of what the view's rows read.
fn revision(app: &AppState, ui: &Ui, (tab, view): (&Opened, ObjectView)) -> u64 {
    let read = (
        app.cluster.stamp(),
        app.config.revision,
        app.workspace.stamp(),
    );
    let held = (
        tab.argo.stamp(),
        tab.sort.stamp(),
        tab.toggled.stamp(),
        tab.shut.stamp(),
    );
    key_of((view, read, held, ui.session.resources.tab_widths.stamp()))
}

/// Whether `view` is drawn on rows: a view of the grid, or why none shows.
pub(super) fn gridded(app: &AppState, tab: &Opened, view: ObjectView) -> bool {
    let rowed = matches!(
        view,
        ObjectView::Describe | ObjectView::Schema | ObjectView::Resources
    );
    (rowed && tab.link.read(app).is_some()) || super::standing(app, tab, view).is_some()
}

/// The band, then why no view shows, or the view's blocks.
fn laid(
    app: &AppState,
    (ui, tab): (&Ui, &Opened),
    (view, cols): (ObjectView, usize),
) -> Vec<(u64, Vec<Row<'static>>)> {
    let band = super::super::moded::object_band(app, (tab, view));
    let mut blocks = vec![(BAND, vec![band])];
    let object = tab.link.read(app);
    blocks.extend(match (super::standing(app, tab, view), object) {
        (Some((said, role)), _) => vec![(STANDING, vec![Field::state(said, role).row()])],
        (None, None) => Vec::new(),
        (None, Some(_)) if view == ObjectView::Schema => schema::blocks(app, tab, cols),
        (None, Some(object)) if view == ObjectView::Resources && object.app.is_some() => {
            let blocks = managed::blocks(app, (ui, tab), cols);
            let owned =
                |(key, rows): (u64, Vec<Row>)| (key, rows.into_iter().map(Row::owned).collect());
            blocks.into_iter().map(owned).collect()
        }
        (None, Some(object)) => describe::blocks(app, (tab, object), cols),
    });
    blocks
}

/// The band's key, and the key of why no view shows.
const BAND: u64 = 0x4241_4e44;
const STANDING: u64 = 0x5354_414e;

impl Pane for ObjectPane {
    type Blocks<'a> = Sheet;
    const SCROLLER: Scroller = Scroller::Resources;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Sheet>> {
        let tab = ui.session.resources.tab()?;
        let view = ui.session.object_view().unwrap_or(tab.view);
        if !gridded(app, tab, view) {
            return None;
        }
        let stamp = revision(app, ui, (tab, view));
        let blocks = tab
            .sheet
            .of((stamp, cols), || laid(app, (ui, tab), (view, cols)));
        let pinned = match blocks.get(1) {
            Some((managed::HEAD, rows)) => 1 + rows.len(),
            _ => 1,
        };
        let sheet = Sheet {
            blocks,
            revision: stamp,
        };
        Some(Grid::kept(sheet, &tab.counted, cols).pinning(pinned))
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

    fn marks(_app: &AppState, ui: &Ui) -> Marks {
        Marks {
            asked: managed::asked(ui),
            ..Marks::default()
        }
    }
}
