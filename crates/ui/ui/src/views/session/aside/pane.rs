//! The sidebar's body as a pane of the grid: each mode's rows as blocks of items, kept by stamp.

use std::cell::Cell;

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};

use super::super::{View, agent_pane, files, mr, overview, resources};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::views::grid::overlay::Marks;
use crate::views::grid::{Cached, Counted, Grid, Itemed, Pane, Place, Row, RowKey, Sheet, key_of};

pub(crate) struct AsidePane;

/// The blocks a body laid, each under its key.
pub(crate) type Blocks = Vec<(u64, Itemed<'static>)>;

/// What the sidebar keeps between frames.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AsideUi {
    /// Where the files' lists stand, the changed ones and the worktree's alike.
    pub files: Place,
    /// Where every other body stands.
    pub rest: Place,
    pub(crate) counted: Counted,
    pub(crate) sheet: Cached<Blocks>,
    /// The body laid last.
    pub(crate) side: Cell<Side>,
}

/// Which body the sidebar shows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Side {
    Changed,
    Browsed,
    Kinds,
    Agent,
    Forge,
    #[default]
    Overview,
    Graphs,
}

/// The body the mode shown asks for.
pub(crate) fn side(app: &AppState, ui: &Ui) -> Side {
    let changed = ui.session.view == View::Diff || files::moded::drifting(app, ui);
    match ui.session.view {
        _ if changed => Side::Changed,
        View::Files => Side::Browsed,
        View::Kubernetes(_) => Side::Kinds,
        View::Agent => Side::Agent,
        View::Forge | View::Job => Side::Forge,
        View::Graphs => Side::Graphs,
        _ => Side::Overview,
    }
}

/// What the body scrolls.
pub(crate) fn scroller(side: Side) -> Scroller {
    match side {
        Side::Changed | Side::Browsed => Scroller::Files,
        Side::Kinds => Scroller::Kinds,
        _ => Scroller::Aside,
    }
}

/// The stamps of what the body's rows read.
fn revision(app: &AppState, ui: &Ui, side: Side) -> u64 {
    let read = match side {
        Side::Changed => files::moded::changed::stamp(app, ui),
        Side::Browsed => files::moded::browsed::stamp(app, ui),
        Side::Kinds => resources::moded::aside::stamp(app, ui),
        Side::Agent => agent_pane::aside::stamp(app),
        Side::Forge => mr::aside::stamp(app, ui),
        Side::Overview => overview::moded::aside::stamp(app),
        Side::Graphs => 0,
    };
    key_of((side, read))
}

/// The body's blocks, their rows owned.
fn laid(app: &AppState, ui: &Ui, (side, cols): (Side, usize)) -> Blocks {
    let blocks = match side {
        Side::Changed => files::moded::changed::blocks(app, ui, cols),
        Side::Browsed => files::moded::browsed::blocks(app, ui, cols),
        Side::Kinds => resources::moded::aside::blocks(app, ui, cols),
        Side::Agent => agent_pane::aside::blocks(app, cols),
        Side::Forge => mr::aside::blocks(app, ui, cols),
        Side::Overview => overview::moded::aside::blocks(app, cols),
        Side::Graphs => Vec::new(),
    };
    let owned = |(id, rows): (u64, Vec<Row>)| (id, rows.into_iter().map(Row::owned).collect());
    let block = |(key, items): (u64, Itemed)| (key, items.into_iter().map(owned).collect());
    blocks.into_iter().map(block).collect()
}

/// What the middle shows, on the chosen ground among the body's rows.
fn chosen(app: &AppState, ui: &Ui, side: Side) -> Vec<Target> {
    match side {
        Side::Changed => files::moded::changed::chosen(app),
        Side::Browsed => files::moded::browsed::chosen(app),
        Side::Kinds => resources::moded::aside::chosen(app, ui),
        Side::Forge => mr::aside::chosen(app, ui),
        _ => Vec::new(),
    }
}

impl Pane for AsidePane {
    type Blocks<'a> = Sheet;
    const SCROLLER: Scroller = Scroller::Aside;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Sheet>> {
        let side = side(app, ui);
        let held = &ui.session.aside;
        held.side.set(side);
        if side == Side::Graphs {
            return None;
        }
        let stamp = revision(app, ui, side);
        let blocks = held.sheet.of((stamp, cols), || laid(app, ui, (side, cols)));
        let sheet = Sheet {
            blocks,
            revision: stamp,
        };
        Some(Grid::kept(sheet, &held.counted, cols))
    }

    fn place(ui: &Ui) -> &Place {
        match scroller(ui.session.aside.side.get()) {
            Scroller::Files => &ui.session.aside.files,
            Scroller::Kinds => &ui.session.resources.kinds,
            _ => &ui.session.aside.rest,
        }
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        match scroller(ui.session.aside.side.get()) {
            Scroller::Files => &mut ui.session.aside.files,
            Scroller::Kinds => &mut ui.session.resources.kinds,
            _ => &mut ui.session.aside.rest,
        }
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.aside()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.aside_mut()
    }

    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        area.pad(Edges::across(ctx.tokens.md, ctx.tokens.md))
    }

    fn scroller(ui: &Ui) -> Scroller {
        scroller(ui.session.aside.side.get())
    }

    fn marks(app: &AppState, ui: &Ui) -> Marks {
        Marks {
            chosen: chosen(app, ui, side(app, ui)),
            ..Marks::default()
        }
    }
}

/// The file the middle shows, where a walk of the files starts while no row is held.
pub(crate) fn chosen_row(app: &AppState, ui: &Ui, cols: usize) -> Option<RowKey> {
    let grid = AsidePane::grid(app, ui, cols)?;
    let path = app
        .workspace
        .changes
        .focused()
        .filter(|_| side(app, ui) == Side::Changed);
    let path = path.or_else(|| app.workspace.active().map(|one| one.path.as_str()));
    let file = Target::File(path?.to_string());
    let at = (0..grid.len()).find(|at| {
        grid.line(*at)
            .is_some_and(|(row, _)| row.target.as_ref() == Some(&file))
    })?;
    grid.key_at(at)
}

/// What a click on the held row does.
#[cfg(test)]
pub(crate) fn held(app: &AppState, ui: &Ui) -> Option<Target> {
    let grid = AsidePane::grid(app, ui, 40)?;
    let at = grid.find(AsidePane::place(ui).held?)?;
    grid.line(at)?.0.target.clone()
}
