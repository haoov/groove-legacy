//! The file view: its text from the grid, its marks on whole cells.

use std::ops::Range;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::shape::band;
use groove_ui_kit::widgets::code::rooms;

use super::marks::{self, Marked};
use super::{across_of, asks, lines_of, measure, numbers, scroll_of};
use crate::Ui;
use crate::components::cells::width;
use crate::components::{Block, Gutters, visible};
use crate::ctx::Ctx;
use crate::grid::paint::painted;
use crate::grid::{Grid, key_of};
use crate::views::session::diff::lined::FileLines;
use crate::views::session::diff::row::{Filed, Marks, count, edited, filed};
use crate::views::session::diff::wrapping::{line_of, wrap_of};
use groove_types::RowKind;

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
    let widest = files.iter().map(|one| width(&one.line.text)).max();
    let across = across_of(ctx, (app, ui), numbers, rect, widest.unwrap_or(0));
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
    let normal = marks::blocked(app, ui);
    ctx.clipped(rect, |ctx| {
        let mut y = rect.y - scroll + first as f32 * height;
        for (at, row) in rows.iter().enumerate() {
            let on = band(rect, y - rect.y, height);
            let number: Vec<String> = match row.part {
                0 => vec![(row.line.at + 1).to_string()],
                _ => Vec::new(),
            };
            let (whole, room) = rooms(ctx, on, block, across);
            let marked = Marked {
                numbers: &number,
                marks: row.marks(),
                cells: width(cut(&row.line.line.text, row.cols.clone())),
                blame: blame.filter(|_| row.marks().caret.is_some()),
                kind: RowKind::Context,
                empty: false,
            };
            marks::under(ctx, (on, whole, room), &marked, block);
            let text = grid.line(first + at).map(|(text, _)| text);
            if let Some(text) = text {
                ctx.clipped(room, |ctx| painted(ctx, (whole, whole), text));
            }
            marks::over(ctx, (on, whole, room), (&marked, text.filter(|_| normal)));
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
    let blocks = FileLines::new(
        editor.buffer,
        &ui.session.coded().shown,
        key,
        wrap_of(app, ui),
    );
    let cols = (rect.w / ctx.cell.width.max(1.0)) as usize;
    Some(Grid::kept(blocks, &ui.session.coded().file_counted, cols))
}

/// The cells `cols` of `text`, on whole characters.
fn cut(text: &str, cols: Range<usize>) -> &str {
    match cols.start {
        0 if cols.end == usize::MAX => text,
        _ => &text[groove_controllers::workspace_service::bytes_of(text, cols).0],
    }
}
