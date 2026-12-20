//! The diff's rows: their text from the grid, their marks on whole cells.

use std::ops::Range;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{DiffView, RowKind};
use groove_ui_kit::shape::band;
use groove_ui_kit::widgets::code::rooms;

use super::marks::{self, Marked};
use super::{across_of, asks, lines_of, measure, numbers, scroll_of};
use crate::Ui;
use crate::components::cells::Wrap;
use crate::components::{Block, Gutters, visible};
use crate::ctx::Ctx;
use crate::grid::Grid;
use crate::grid::paint::painted;
use crate::views::session::Face;
use crate::views::session::diff::diffed::DiffRows;
use crate::views::session::diff::row::{Marks, Side, Streamed, count, marked};
use crate::views::session::diff::wrapping::{Starts, line_of, wrap_of};

/// The marks of the lines in view, the first one's row, and how the lines wrap.
struct Window<'a> {
    rows: &'a [Streamed],
    first: usize,
    wrap: Option<&'a (Starts, usize)>,
    indent: usize,
}

/// How the rows stand: in view, scrolled down and across, under which gutter.
struct Look<'a> {
    window: Range<usize>,
    scroll: f32,
    across: f32,
    numbers: Gutters,
    blame: Option<(&'a str, Option<&'a str>)>,
    /// The view and side drawn, and whether a click lands on them.
    on: (DiffView, Side, bool),
}

/// Draws one side of the diff's rows in `rect`; the clickable one says where a click lands.
pub(super) fn surface(
    ctx: &mut Ctx,
    rect: Rect,
    (app, ui): (&AppState, &Ui),
    (side, clickable): (Side, bool),
) {
    let view = measure::code_cols(ctx, (app, ui), rect);
    let Face::Stream(diff) = view else {
        return;
    };
    let total = count(app, ui, view);
    let scroll = scroll_of(ctx, ui, rect, total);
    let window = visible(ctx, rect, total, scroll);
    let wrap = wrap_of(app, ui);
    let lines = lines_of(window.clone(), wrap.as_ref().map(|(starts, _)| &starts[..]));
    let rows = marked(app, ui, (diff, side), lines.clone());
    let numbers = numbers(app, ui, view);
    let widest = rows.iter().map(|one| one.cells).max().unwrap_or(0);
    let across = across_of(ctx, (app, ui), numbers, rect, widest);
    if clickable {
        let at = (window.clone(), numbers, (scroll, across));
        asks(ctx, (ui.session.surface(), rect), at);
    }
    super::super::held::banded(ctx, (app, ui), rect, (window.clone(), scroll, clickable));
    let said = super::super::blame::shown(ctx, app, ui, side != Side::Old);
    let changes = &super::super::diffed(app, ui).changes;
    let indent = changes.focused().and_then(|path| changes.get(path));
    let shown = Window {
        rows: &rows,
        first: lines.start,
        wrap: wrap.as_ref(),
        indent: indent.map_or(1, |file| file.indent),
    };
    let look = Look {
        window,
        scroll,
        across,
        numbers,
        blame: said
            .as_ref()
            .map(|one| (one.text.as_str(), one.sha.as_deref())),
        on: (diff, side, clickable),
    };
    paint(ctx, rect, (app, ui), &shown, &look);
}

/// The row's marks, which of its line's rows it is, its marks cut to that row, and its cells.
fn piece<'a>(shown: &'a Window, row: usize) -> Option<(&'a Streamed, usize, Option<Marks>, usize)> {
    let Some((starts, cols)) = shown.wrap else {
        let one = shown.rows.get(row.checked_sub(shown.first)?)?;
        return Some((one, 0, None, one.cells));
    };
    let (at, part) = line_of(starts, row);
    let one = shown.rows.get(at.checked_sub(shown.first)?)?;
    let on = Wrap::of(&one.text, shown.indent, *cols).cells(part);
    let cut = one
        .marks
        .piece(part, (on.start, on.end), on.end >= one.cells);
    let cells = on.end.min(one.cells).saturating_sub(on.start);
    Some((one, part, Some(cut), cells))
}

/// Each row: its ground and gutter, its text from the grid, then the marks over it.
fn paint(ctx: &mut Ctx, rect: Rect, (app, ui): (&AppState, &Ui), shown: &Window, look: &Look) {
    let (view, side, clickable) = look.on;
    let Some(grid) = grid_of(ctx, rect, (app, ui), (view, side)) else {
        return;
    };
    let (height, block) = (ctx.tokens.line, Block::of(ctx, look.numbers));
    let normal = marks::blocked(app, ui);
    ctx.clipped(rect, |ctx| {
        for row in look.window.clone() {
            let y = row as f32 * height - look.scroll;
            let on = band(rect, y, height);
            let Some((one, part, cut, cells)) = piece(shown, row) else {
                continue;
            };
            let marks = cut.as_ref().unwrap_or(&one.marks);
            let (whole, room) = rooms(ctx, on, block, look.across);
            let marked = Marked {
                numbers: if part == 0 { &one.gutters } else { &[] },
                marks,
                cells,
                blame: look.blame.filter(|_| marks.caret.is_some()),
                kind: one.kind,
                empty: one.empty,
            };
            marks::under(ctx, (on, whole, room), &marked, block);
            match (grid.line(row), one.kind) {
                (Some((text, _)), RowKind::Gap(_)) => painted(ctx, (on, on), text),
                (Some((text, _)), _) => ctx.clipped(room, |ctx| painted(ctx, (whole, whole), text)),
                (None, _) => {}
            }
            let text = grid.line(row).map(|(text, _)| text).filter(|_| normal);
            marks::over(ctx, (on, whole, room), (&marked, text));
            if !clickable {
                continue;
            }
            if let Some(column) = marks.caret {
                super::super::popup::anchor(ctx, on, column);
            }
            if let RowKind::Gap(_) = one.kind {
                let at = (look.numbers, Face::Stream(view), side);
                super::super::offers::gap_marks(ctx, on, row, at);
            }
        }
    });
}

/// The grid one side of the diff is laid on, kept across frames.
fn grid_of<'a>(
    ctx: &Ctx,
    rect: Rect,
    (app, ui): (&'a AppState, &'a Ui),
    (view, side): (DiffView, Side),
) -> Option<Grid<DiffRows<'a>>> {
    let wide = (rect.w / ctx.cell.width.max(1.0)) as usize;
    let at = (wrap_of(app, ui), wide);
    let slot = ui.session.slot();
    let rows = DiffRows::new((app, slot), &ui.session.coded().shown, (view, side), at)?;
    let counted = &ui.session.coded().diff_counted[usize::from(side == Side::New)];
    Some(Grid::kept(rows, counted, wide))
}
