//! A pane of the grid: what a view gives it, what it keeps between frames, how it is drawn.

use std::ops::Range;

use groove_controllers::{AppState, Command};
use groove_gfx::Rect;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::band;
use groove_ui_kit::widgets::cell_rows;

use groove_ui_kit::grid::ink::cell_row;

use super::overlay::{self, Marks};
use super::paint::painted;
use super::slash;
use super::{Blocks, Grid, Row, RowKey, Sight};
use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::views::session::cards;
use groove_ui_kit::grid::here_ground;

/// Where a pane stands: the row held, its scroll from the top, or from the end if `ENDED`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Place {
    pub held: Option<RowKey>,
    pub scroll: f32,
    /// The cursor's cell on the row held.
    pub col: usize,
    /// Where the selection starts, while it holds more than the cursor's cell.
    pub anchor: Option<(RowKey, usize)>,
    /// The selection holds whole rows.
    pub rows: bool,
}

/// What a view gives its pane: its rows at a width, where it keeps its place and its room.
pub(crate) trait Pane: 'static {
    type Blocks<'a>: Blocks<Target = crate::hit::Target>;
    const SCROLLER: Scroller;
    /// Whether it rests on its last row, its scroll kept from the end.
    const ENDED: bool = false;
    /// The region whose NORMAL draws a block cursor on it.
    const CURSOR: Option<crate::Region> = None;
    /// Whether `h` and `l` move by column.
    const COLUMNS: bool = false;
    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Self::Blocks<'a>>>;
    fn place(ui: &Ui) -> &Place;
    fn place_mut(ui: &mut Ui) -> &mut Place;
    fn laid(hits: &Hits) -> &Laid;
    fn laid_mut(hits: &mut Hits) -> &mut Laid;
    /// Where its rows stand in `area`.
    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        cards::room(ctx, area)
    }
    /// The letter keys every row of the pane answers.
    fn acts(_app: &AppState, _ui: &Ui) -> Vec<(char, crate::hit::Target)> {
        Vec::new()
    }
    /// What its state marks over its rows.
    fn marks(_app: &AppState, _ui: &Ui) -> Marks {
        Marks::default()
    }
    fn held(_app: &AppState, ui: &Ui) -> Option<RowKey> {
        Self::place(ui).held
    }
    /// What its state marks over the rows in `rows`.
    fn marks_in(
        app: &AppState,
        ui: &Ui,
        _grid: &Grid<Self::Blocks<'_>>,
        _rows: Range<usize>,
    ) -> Marks {
        Self::marks(app, ui)
    }
    /// How far down it stands, from its top.
    fn scroll(ui: &Ui) -> f32 {
        Self::place(ui).scroll
    }
    fn scroller(_ui: &Ui) -> Scroller {
        Self::SCROLLER
    }
    /// What it tells the frame once its rows are drawn.
    fn drew(_ctx: &mut Ctx, _app: &AppState, _ui: &Ui, _drew: Drew) {}
    /// Holds `key`, and what holding it asks.
    fn hold(ui: &mut Ui, _app: &AppState, key: Option<RowKey>) -> Vec<Command> {
        Self::place_mut(ui).held = key;
        Vec::new()
    }
}

/// Where a pane drew its scrolled rows: their room, the grid rows in sight, the scroll from the top.
pub(crate) struct Drew {
    pub under: Rect,
    pub seen: Range<usize>,
    pub pinned: usize,
    pub scroll: f32,
}

/// The pane's rows in sight at its scroll, the held row on its band; the grid and its sight.
pub(crate) fn drawn<'a, P: Pane>(
    ctx: &mut Ctx,
    app: &'a AppState,
    ui: &'a Ui,
    area: Rect,
) -> Option<(Grid<P::Blocks<'a>>, Sight)> {
    let (area, foot) = slash::footed::<P>(ctx, ui, area);
    let (body, grid, sight) = sighted::<P>(ctx, (app, ui), area)?;
    let scroll = scrolled::<P>(sight, P::scroll(ui));
    let held = P::held(app, ui).and_then(|one| grid.find(one));
    let seen = sight.seen(scroll);
    let mut marks = P::marks_in(app, ui, &grid, seen.clone());
    let laid = (P::laid(ctx.app.hits).cols, ctx.now);
    slash::marked::<P>(ui, (&grid, seen.clone()), laid, &mut marks);
    super::cursor::marked::<P>((app, ui), (&grid, held), laid, &mut marks);
    let stuck = grid.stuck(sight, scroll);
    let top = sight.head() + stuck.map_or(0.0, |_| sight.line);
    let laid = |ctx: &mut Ctx, rows: Vec<(usize, &Row<'static>)>, at: Option<f32>| {
        let placed = rows.into_iter().map(|(row, one)| {
            let line = band(body, at.unwrap_or_else(|| sight.y(row, scroll)), sight.line);
            (
                line,
                one,
                (grid.chain(row), held == Some(row), grid.key_at(row)),
            )
        });
        laid_rows(ctx, body, placed.collect(), &marks);
    };
    let shown = grid.chain_head(seen.start.min(grid.len().saturating_sub(1)))..seen.end;
    ctx.clipped(below(area, body, top), |ctx| {
        laid(ctx, grid.rows(shown), None)
    });
    ctx.clipped(area, |ctx| laid(ctx, grid.rows(0..grid.pinned), None));
    if let Some(head) = stuck {
        ctx.clipped(area, |ctx| {
            laid(ctx, grid.rows(head..head + 1), Some(sight.head()))
        });
    }
    let drew = Drew {
        under: below(body, body, top),
        seen,
        pinned: grid.pinned,
        scroll: kept::<P>(sight, scroll),
    };
    P::drew(ctx, app, ui, drew);
    if let Some(foot) = foot {
        slash::typed_at::<P>(ctx, ui, Rect::new(body.x, foot.y, body.w, foot.h));
    }
    Some((grid, sight))
}

/// The pane's room, its grid at the room's width, and the sight over it.
fn sighted<'a, P: Pane>(
    ctx: &mut Ctx,
    (app, ui): (&'a AppState, &'a Ui),
    area: Rect,
) -> Option<(Rect, Grid<P::Blocks<'a>>, Sight)> {
    let body = P::room(ctx, area);
    let cols = (body.w / cell(ctx)).max(0.0) as usize;
    let laid = P::laid_mut(ctx.app.hits);
    (laid.room, laid.cols) = (body, cols);
    let grid = P::grid(app, ui, cols)?;
    let sight = Sight {
        rows: grid.len(),
        line: ctx.cell.height,
        room: body.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    ctx.app.hits.scrolls(P::scroller(ui), sight.extent());
    Some((body, grid, sight))
}

/// Where the scrolled rows show: under the pinned and stuck rows of `body`, as wide as `area`.
fn below(area: Rect, body: Rect, top: f32) -> Rect {
    let clip = Spec::default().height(body.y - area.y + top);
    column_in(area, [clip, Spec::fill()])[1]
}

/// Each row on its line; the rows a terminal printed painted together as its cells.
fn laid_rows(ctx: &mut Ctx, body: Rect, placed: Vec<Placed>, marks: &Marks) {
    let (mut inked, mut ghost) = (Vec::new(), false);
    for (line, row, (chain, held, key)) in placed {
        let whole = band(line, 0.0, line.h * chain as f32);
        if chain > 0 {
            ghost = overlay::ghosted(row, marks);
        }
        match row.inked() {
            true if held => here_ground(ctx, whole),
            true => {}
            false => lay(ctx, (line, whole), (row, held, ghost), (key, marks)),
        }
        if row.inked() {
            inked.push(cell_row(line, (row, key), marks));
        }
    }
    if !inked.is_empty() {
        cell_rows(ctx, body, &inked);
    }
}

/// A row on its line, the rows it heads, whether it is held, and its key.
type Placed<'r> = (Rect, &'r Row<'static>, (usize, bool, Option<RowKey>));

/// One row on `line`: the overlay under the rows it heads, the held band, the row, the overlay over.
fn lay(
    ctx: &mut Ctx,
    (line, whole): (Rect, Rect),
    (row, held, ghost): (&Row, bool, bool),
    (key, marks): (Option<RowKey>, &Marks),
) {
    let heads = whole.h > 0.0;
    if heads {
        overlay::under(ctx, whole, (row, marks));
    }
    if held {
        here_ground(ctx, whole);
    }
    overlay::found(ctx, line, key, marks);
    if ghost {
        ctx.fading(groove_ui_kit::base::tokens::GHOST);
    }
    painted(ctx, (line, if heads { whole } else { line }), row);
    if ghost {
        ctx.fading(1.0);
    }
    overlay::caret(ctx, line, (key, row), marks);
    if heads {
        overlay::over(ctx, whole, (row, marks));
    }
}

/// The scroll from the end a place keeps as `kept`.
pub(crate) fn scrolled<P: Pane>(sight: Sight, kept: f32) -> f32 {
    match P::ENDED {
        true => kept.min(sight.extent()),
        false => sight.ended(kept),
    }
}

/// The scroll a place keeps for `scroll` from the end.
pub(crate) fn kept<P: Pane>(sight: Sight, scroll: f32) -> f32 {
    match P::ENDED {
        true => scroll,
        false => sight.extent() - scroll,
    }
}
