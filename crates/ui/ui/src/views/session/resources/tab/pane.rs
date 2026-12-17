//! The open object's views drawn on rows, as a pane of the grid.

use std::cell::RefCell;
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
use crate::views::grid::{Blocks, Grid, Pane, Place, Row, key_of};

pub(crate) struct ObjectPane;

type Sheets = Rc<[(u64, Vec<Row<'static>>)]>;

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
#[derive(Debug, Default)]
pub struct Kept {
    kept: RefCell<Option<(u64, Sheets)>>,
}

impl Kept {
    fn of(&self, stamp: u64, lay: impl FnOnce() -> Vec<(u64, Vec<Row<'static>>)>) -> Sheets {
        let mut kept = self.kept.borrow_mut();
        if let Some((at, laid)) = kept.as_ref()
            && *at == stamp
        {
            return laid.clone();
        }
        let laid: Sheets = lay().into();
        *kept = Some((stamp, laid.clone()));
        laid
    }
}

impl Clone for Kept {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for Kept {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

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

/// Whether `view` is drawn on rows.
pub(super) fn gridded(view: ObjectView) -> bool {
    matches!(
        view,
        ObjectView::Describe | ObjectView::Schema | ObjectView::Resources
    )
}

impl Pane for ObjectPane {
    type Blocks<'a> = Sheet;
    const SCROLLER: Scroller = Scroller::Resources;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Sheet>> {
        let tab = ui.session.resources.tab()?;
        let object = tab.link.read(app)?;
        let view = ui.session.object_view().unwrap_or(tab.view);
        if !gridded(view) {
            return None;
        }
        let stamp = revision(app, ui, (tab, view));
        let blocks = tab.sheet.of(key_of((stamp, cols)), || match view {
            ObjectView::Schema => schema::blocks(app, tab, cols),
            ObjectView::Resources if object.app.is_some() => {
                let blocks = managed::blocks(app, (ui, tab), cols);
                let owned = |(key, rows): (u64, Vec<Row>)| {
                    (key, rows.into_iter().map(Row::owned).collect())
                };
                blocks.into_iter().map(owned).collect()
            }
            _ => describe::blocks(app, (tab, object), cols),
        });
        let pinned = match blocks.first() {
            Some((managed::HEAD, rows)) => rows.len(),
            _ => 0,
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
            drop: None,
        }
    }
}
