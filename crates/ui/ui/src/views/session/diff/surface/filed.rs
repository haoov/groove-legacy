//! The file view with no note among its lines: its text from the grid, its marks on whole cells.

use std::ops::Range;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::shape::band;
use groove_ui_kit::widgets::code::rooms;

use super::marks::{self, Marked};
use super::{asks, measure, numbers, scroll_of};
use crate::Ui;
use crate::components::cells::width;
use crate::components::{Block, Gutters, visible};
use crate::ctx::Ctx;
use crate::views::grid::paint::painted;
use crate::views::grid::{Grid, key_of};
use crate::views::session::diff::lined::FileLines;
use crate::views::session::diff::row::{Filed, Marks, count, edited, filed};
use crate::views::session::diff::wrapping::{line_of, wrap_of};

/// One row of the window: the line it shows, which of its rows, and where that row's columns start.
struct Shown<'a> {
    line: &'a Filed,
    part: usize,
    /// The columns of the line this row shows.
    cols: Range<usize>,
    /// The line's marks cut to this row, while lines wrap.
    cut: Option<Marks>,
}

impl Shown<'_> {
    fn marks(&self) -> &Marks {
        self.cut.as_ref().unwrap_or(&self.line.marks)
    }
}

/// Draws the file view's rows in `rect`, and says where a click can land.
pub(super) fn surface(ctx: &mut Ctx, rect: Rect, app: &AppState, ui: &Ui) {
    let view = measure::code_cols(ctx, (app, ui), rect);
    let total = count(app, ui, view);
    let scroll = scroll_of(ctx, ui, rect, total);
    let window = visible(ctx, rect, total, scroll);
    let wrap = wrap_of(app, ui);
    let lines = lines_of(window.clone(), wrap.as_ref().map(|(starts, _)| &starts[..]));
    let files = filed(app, ui, lines.clone());
    let rows = rows_of(&files, window.clone(), lines.start, wrap.as_ref());
    let numbers = numbers(app, ui, view);
    let across = across_of(ctx, (app, ui), numbers, rect, &files);
    asks(
        ctx,
        (ui.session.surface(), rect),
        (window.clone(), numbers, (scroll, across)),
    );
    super::super::held::banded(ctx, (app, ui), rect, (window.clone(), scroll, true));
    let said = super::super::blame::shown(ctx, app, ui, true);
    let blame = said
        .as_ref()
        .map(|one| (one.text.as_str(), one.sha.as_deref()));
    let first = (window.start, scroll);
    paint(ctx, rect, (app, ui), (&rows, first, numbers, across), blame);
}

/// The lines the rows in `window` show.
fn lines_of(window: Range<usize>, starts: Option<&[usize]>) -> Range<usize> {
    let Some(starts) = starts else {
        return window;
    };
    let first = line_of(starts, window.start).0;
    let last = line_of(starts, window.end.saturating_sub(1)).0;
    first..(last + 1).max(first)
}

/// Each row of `window` and the line it shows, its marks cut to the row while lines wrap.
fn rows_of<'a>(
    files: &'a [Filed],
    window: Range<usize>,
    first: usize,
    wrap: Option<&(crate::views::session::diff::wrapping::Starts, usize)>,
) -> Vec<Shown<'a>> {
    window
        .filter_map(|row| {
            let Some((starts, cols)) = wrap else {
                let line = files.get(row - first)?;
                let cols = 0..usize::MAX;
                return Some(Shown {
                    line,
                    part: 0,
                    cols,
                    cut: None,
                });
            };
            let (at, part) = line_of(starts, row);
            let line = files.get(at - first)?;
            let on = crate::components::cells::Wrap::of(&line.line.text, 1, *cols).cells(part);
            let (from, to) = (on.start, on.end);
            let tail = to >= crate::components::cells::width(&line.line.text);
            let cut = Some(line.marks.piece(part, (from, to), tail));
            Some(Shown {
                line,
                part,
                cols: from..to,
                cut,
            })
        })
        .collect()
}

/// How far the rows in view are scrolled sideways, inside what their widest allows.
fn across_of(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    numbers: Gutters,
    rect: Rect,
    files: &[Filed],
) -> f32 {
    let wraps = wrap_of(app, ui).is_some_and(|(_, cols)| cols < super::super::wrapping::UNWRAPPED);
    let texts = files.iter().map(|one| one.line.text.as_str());
    let reach = match wraps {
        true => 0.0,
        false => crate::components::across_extent(ctx, numbers, rect, texts),
    };
    let scroller = crate::hit::Scroller::Across(ui.session.surface());
    ctx.app.hits.scrolls(scroller, reach);
    ui.session.across().min(reach)
}

/// Each row: its gutter and bands, its text from the grid, then the marks over it.
fn paint(
    ctx: &mut Ctx,
    rect: Rect,
    (app, ui): (&AppState, &Ui),
    (rows, (first, scroll), numbers, across): (&[Shown], (usize, f32), Gutters, f32),
    blame: Option<(&str, Option<&str>)>,
) {
    let Some(grid) = grid_of(ctx, rect, (app, ui)) else {
        return;
    };
    let (height, block) = (ctx.tokens.line, Block::of(ctx, numbers));
    ctx.clipped(rect, |ctx| {
        let mut y = rect.y - scroll + first as f32 * height;
        for (at, row) in rows.iter().enumerate() {
            let on = band(rect, y - rect.y, height);
            let number = (row.part == 0).then(|| (row.line.at + 1).to_string());
            let (whole, room) = rooms(ctx, on, block, across);
            let marked = Marked {
                number: number.as_deref(),
                marks: row.marks(),
                cells: width(cut(&row.line.line.text, row.cols.clone())),
                blame: blame.filter(|_| row.marks().caret.is_some()),
            };
            marks::under(ctx, (on, whole, room), &marked, block);
            if let Some((text, _)) = grid.line(first + at) {
                ctx.clipped(room, |ctx| painted(ctx, (whole, whole), text));
            }
            marks::over(ctx, (on, whole, room), &marked);
            if let Some(column) = row.marks().caret {
                super::super::popup::anchor(ctx, on, column);
            }
            y += height;
        }
    });
}

/// The grid the file's lines are laid on, kept across frames.
fn grid_of<'a>(
    ctx: &Ctx,
    rect: Rect,
    (app, ui): (&'a AppState, &'a Ui),
) -> Option<Grid<FileLines<'a>>> {
    let editor = edited(app, ui)?;
    let key = key_of(editor.path.as_ref());
    let blocks = FileLines::new(editor.buffer, &ui.session.kept.shown, key, wrap_of(app, ui));
    let cols = (rect.w / ctx.cell.width.max(1.0)) as usize;
    Some(Grid::kept(blocks, &ui.session.kept.file_counted, cols))
}

/// The cells `cols` of `text`, on whole characters.
fn cut(text: &str, cols: Range<usize>) -> &str {
    match cols.start {
        0 if cols.end == usize::MAX => text,
        _ => &text[groove_controllers::workspace_service::bytes_of(text, cols).0],
    }
}
