//! A log as a pane of the grid: its place, its scroll, and the caret's marks over its rows.

use std::ops::Range;

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::{Stream, banded, job, marks, pod};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Drew, Grid, Pane, Place, RowKey};
use crate::hit::{Chars, Hits, Scroller, Target, chat::Laid};
use crate::views::session::Surface;
use groove_ui_kit::widgets::scrollbar;

/// A pod's log, under the object's band.
pub(crate) struct LogPane;

impl Pane for LogPane {
    type Blocks<'a> = Stream<'a>;
    const SCROLLER: Scroller = Scroller::Resources;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Code);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Stream<'a>>> {
        let stream = pod::stream(app, ui, cols)?;
        let pinned = stream.head.len();
        let tab = ui.session.resources.tab()?;
        Some(Grid::kept(stream, &tab.logs.counted, cols).pinning(pinned))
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

    fn scroll(ui: &Ui) -> f32 {
        ui.session.scroll()
    }

    fn scroller(ui: &Ui) -> Scroller {
        Scroller::Code(ui.session.surface())
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.stream()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.stream_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn held(app: &AppState, ui: &Ui) -> Option<RowKey> {
        let band = Self::place(ui).held.filter(|one| banded(Some(*one)));
        band.or_else(|| marks::caret(ui, &pod::log(app, ui)?))
    }

    fn hold(ui: &mut Ui, _app: &AppState, key: Option<RowKey>) -> Vec<groove_controllers::Command> {
        Self::place_mut(ui).held = key.filter(|one| banded(Some(*one)));
        Vec::new()
    }

    fn marks_in(_app: &AppState, ui: &Ui, grid: &Grid<Stream>, rows: Range<usize>) -> Marks {
        marked(ui, grid, rows)
    }

    fn drew(ctx: &mut Ctx, _app: &AppState, ui: &Ui, drew: Drew) {
        if let Some(tab) = ui.session.resources.tab() {
            tab.logs.sight.set((ctx.tokens.line, drew.seen.len()));
        }
        coded(ctx, ui.session.surface(), drew);
    }
}

/// A pipeline job's log, in place of the MR.
pub(crate) struct JobPane;

impl Pane for JobPane {
    type Blocks<'a> = Stream<'a>;
    const SCROLLER: Scroller = Scroller::Code(Surface::Job);
    const CURSOR: Option<crate::Region> = Some(crate::Region::Code);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Stream<'a>>> {
        let stream = job::stream(app, ui, cols)?;
        let pinned = stream.head.len();
        Some(Grid::kept(stream, &ui.session.job_counted, cols).pinning(pinned))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.session.job_place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.session.job_place
    }

    fn scroll(ui: &Ui) -> f32 {
        ui.session.job_scroll
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.job()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.job_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn held(app: &AppState, ui: &Ui) -> Option<RowKey> {
        let band = Self::place(ui).held.filter(|one| banded(Some(*one)));
        band.or_else(|| marks::caret(ui, &job::log(app, ui)?))
    }

    fn hold(ui: &mut Ui, _app: &AppState, key: Option<RowKey>) -> Vec<groove_controllers::Command> {
        Self::place_mut(ui).held = key.filter(|one| banded(Some(*one)));
        Vec::new()
    }

    fn marks_in(_app: &AppState, ui: &Ui, grid: &Grid<Stream>, rows: Range<usize>) -> Marks {
        marked(ui, grid, rows)
    }

    fn drew(ctx: &mut Ctx, _app: &AppState, _ui: &Ui, drew: Drew) {
        coded(ctx, Surface::Job, drew);
    }
}

/// The marks over the lines in `rows` of the grid.
fn marked(ui: &Ui, grid: &Grid<Stream>, rows: Range<usize>) -> Marks {
    let Some(log) = grid.blocks.log.as_ref() else {
        return Marks::default();
    };
    let first = grid.blocks.head.len();
    let rows = rows.start.max(first) - first..rows.end.max(first) - first;
    if rows.is_empty() {
        return Marks::default();
    }
    marks::marks(ui, log, rows)
}

/// Where the lines stood, for a click to land the caret and the caret to keep in sight; the scrollbar.
fn coded(ctx: &mut Ctx, surface: Surface, drew: Drew) {
    let rows =
        drew.seen.start.saturating_sub(drew.pinned)..drew.seen.end.saturating_sub(drew.pinned);
    ctx.app.hits.showing(surface, rows);
    ctx.hit(drew.under, Target::Code);
    ctx.app.hits.code_at(surface, drew.under);
    let chars = Chars {
        left: drew.under.x,
        advance: ctx.cell.width,
        scroll: drew.scroll,
    };
    ctx.app.hits.characters(surface, chars);
    let extent = ctx.app.hits.extent(Scroller::Code(surface));
    let offset = drew.scroll.min(extent);
    if let Some(track) = scrollbar(ctx, drew.under, (offset, extent)) {
        ctx.hit(track, Target::Thumb(Scroller::Code(surface)));
    }
}
