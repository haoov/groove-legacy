//! The open object's views drawn on rows, as a pane of the grid.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::super::ObjectView;
use super::super::opened::Opened;
use super::{describe, managed, schema};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::sheet::Stamps;
use crate::grid::{Cached, Field, Grid, Itemed, Pane, Place, Row, Sheet, key_of, whole};
use crate::hit::{Hits, Scroller, chat::Laid};

pub(crate) struct ObjectPane;

/// The blocks a tab laid last and the items stamped apart, under the stamp they stand for.
pub(crate) type Kept = Cached<(Rc<Vec<(u64, Itemed<'static>)>>, Rc<Stamps>)>;

/// The stamps of what the view's rows read: all but the health, then with it.
fn revision(app: &AppState, ui: &Ui, (tab, view): (&Opened, ObjectView)) -> (u64, u64) {
    let cluster = &app.cluster;
    let (object, release) = (tab.link.pod(), super::stamped::release(app, &tab.link));
    let read = (
        cluster
            .store
            .stamps(super::wants::READER, (&object, release.as_ref())),
        (cluster.found.stamp(), cluster.scanned),
        app.config.revision,
        app.workspace.stamp(),
    );
    let held = (
        tab.argo.stamp(),
        tab.sort.stamp(),
        tab.toggled.stamp(),
        tab.shut.stamp(),
    );
    let base = key_of((view, read, held, ui.session.resources.tab_widths.stamp()));
    let trees = cluster.store.trees(super::wants::READER);
    (base, key_of((base, trees)))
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
    (view, cols, base): (ObjectView, usize, u64),
) -> (Rc<Vec<(u64, Itemed<'static>)>>, Rc<Stamps>) {
    #[cfg(test)]
    LAID.with(|one| one.set(one.get() + 1));
    let band = super::super::moded::object_band(app, (tab, view));
    let mut blocks = vec![(BAND, whole(vec![band]))];
    let object = tab.link.read(app);
    let mut stamps = Stamps::new();
    blocks.extend(match (super::standing(app, tab, view), object) {
        (Some((said, role)), _) => {
            vec![(STANDING, whole(vec![Field::state(said, role).row()]))]
        }
        (None, None) => Vec::new(),
        (None, Some(_)) if view == ObjectView::Schema => wholes(schema::blocks(app, tab, cols)),
        (None, Some(object)) if view == ObjectView::Resources && object.app.is_some() => {
            let (blocks, wide) = managed::blocks(app, (ui, tab), cols);
            stamps = super::stamped::resources(app, tab, (base, &wide));
            let owned =
                |(id, rows): (u64, Vec<Row>)| (id, rows.into_iter().map(Row::owned).collect());
            let items = |(key, items): (u64, Itemed)| (key, items.into_iter().map(owned).collect());
            blocks.into_iter().map(items).collect()
        }
        (None, Some(object)) => describe::blocks(app, (tab, object), cols),
    });
    (Rc::new(blocks), Rc::new(stamps))
}

#[cfg(test)]
thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times a tab's rows were built on this thread.
#[cfg(test)]
pub(crate) fn sheets_laid() -> usize {
    LAID.with(std::cell::Cell::get)
}

/// Each block as one item.
fn wholes(blocks: Vec<(u64, Vec<Row<'static>>)>) -> Vec<(u64, Itemed<'static>)> {
    blocks
        .into_iter()
        .map(|(key, rows)| (key, whole(rows)))
        .collect()
}

/// The band's key, and the key of why no view shows.
const BAND: u64 = 0x4241_4e44;
const STANDING: u64 = 0x5354_414e;

impl Pane for ObjectPane {
    type Blocks<'a> = Sheet;
    const SCROLLER: Scroller = Scroller::Resources;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Object);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Sheet>> {
        let tab = ui.session.resources.tab()?;
        let view = ui.session.object_view().unwrap_or(tab.view);
        if !gridded(app, tab, view) {
            return None;
        }
        let (base, stamp) = revision(app, ui, (tab, view));
        let built = tab
            .sheet
            .of((stamp, cols), || laid(app, (ui, tab), (view, cols, base)));
        let (blocks, stamps) = (built.0.clone(), built.1.clone());
        let pinned = match blocks.get(1) {
            Some((managed::HEAD, items)) => 1 + crate::grid::sheet::rows(items),
            _ => 1,
        };
        let sheet = Sheet {
            blocks,
            revision: stamp,
            stamps,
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
