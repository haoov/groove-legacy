//! A cell grid drawn as one batch: grounds and box glyphs as quads, text as runs of one ink.

use crate::cell::WIDE_SPACER;
use crate::quads::QuadPass;
use crate::text::TextPass;
use crate::{Cell, CellGrid, Color, Font, Fonts, Rect, Size, TextRun, TextStyle, Weight, boxdraw};

/// Where a grid's quads and runs go.
pub(crate) struct Passes<'a> {
    pub(crate) layer: usize,
    pub(crate) quads: &'a mut QuadPass,
    pub(crate) text: &'a mut TextPass,
    pub(crate) fonts: &'a mut Fonts,
    pub(crate) size: Size,
}

/// How far a cell may stand from the glyph advance for a run to keep to its cells.
const FIT: f32 = 0.01;

/// Characters of one ink from cell `from`, not yet drawn.
struct Open {
    from: usize,
    fg: Color,
    bold: bool,
    text: String,
}

/// Each row: its grounds, then its box glyphs and its runs.
pub(crate) fn push_grid(grid: &CellGrid, to: &mut Passes) {
    let advance = to.fonts.advance(grid.font_size);
    let fits = (grid.cell.width - advance).abs() < FIT;
    for row in 0..grid.rows {
        let cells = &grid.cells[row * grid.cols..(row + 1) * grid.cols];
        grounds(grid, row, cells, to);
        inks(grid, (row, fits), cells, to);
    }
}

/// One quad a stretch of cells sharing a ground.
fn grounds(grid: &CellGrid, row: usize, cells: &[Cell], to: &mut Passes) {
    let mut col = 0;
    while col < cells.len() {
        let bg = cells[col].bg;
        let end = col + cells[col..].iter().take_while(|one| one.bg == bg).count();
        if !bg.is_transparent() {
            let rect = span(grid, row, (col, end));
            to.quads.push(to.layer, rect, bg, 1.0, grid.clip, to.size);
        }
        col = end;
    }
}

/// Runs of one ink, cut at a box glyph, a wide character or one the mono family lacks;
/// one character a run when the cell is not the glyph advance.
fn inks(grid: &CellGrid, (row, fits): (usize, bool), cells: &[Cell], to: &mut Passes) {
    let mut open: Option<Open> = None;
    for (col, cell) in cells.iter().enumerate() {
        let ch = cell.ch;
        if ch == ' ' && fits {
            if let Some(open) = open.as_mut() {
                open.text.push(' ');
            }
            continue;
        }
        if cell.is_blank() || boxed(grid, (col, row), cell, to) {
            shut(grid, row, open.take(), to);
            continue;
        }
        let wide = cells
            .get(col + 1)
            .is_some_and(|next| next.ch == WIDE_SPACER);
        let alone = !fits || wide || !to.fonts.covers_char(ch);
        let joins = |one: &Open| one.fg == cell.fg && one.bold == cell.bold;
        match open.as_mut() {
            Some(one) if !alone && joins(one) => one.text.push(boxdraw::plain(ch)),
            _ => {
                shut(grid, row, open.take(), to);
                open = Some(Open {
                    from: col,
                    fg: cell.fg,
                    bold: cell.bold,
                    text: boxdraw::plain(ch).to_string(),
                });
                if alone {
                    shut(grid, row, open.take(), to);
                }
            }
        }
    }
    shut(grid, row, open, to);
}

/// Draws a box or block glyph as quads; `false` when the font draws it.
fn boxed(grid: &CellGrid, (col, row): (usize, usize), cell: &Cell, to: &mut Passes) -> bool {
    if cell.ch.is_ascii() {
        return false;
    }
    let at = span(grid, row, (col, col + 1));
    let Some(boxes) = boxdraw::quads(cell.ch, at.x, at.y, at.w, at.h, grid.font_size) else {
        return false;
    };
    for ([x0, y0, x1, y1], alpha) in boxes {
        let rect = Rect::new(x0, y0, x1 - x0, y1 - y0);
        to.quads
            .push(to.layer, rect, cell.fg, alpha, grid.clip, to.size);
    }
    true
}

/// The run as one line of text from its first cell, its trailing blanks dropped.
fn shut(grid: &CellGrid, row: usize, open: Option<Open>, to: &mut Passes) {
    let Some(Open {
        from,
        fg,
        bold,
        mut text,
    }) = open
    else {
        return;
    };
    text.truncate(text.trim_end().len());
    let at = span(grid, row, (from, from + 1));
    let weight = if bold { Weight::Bold } else { Weight::Light };
    let style = TextStyle {
        font: Font::Mono,
        weight,
        size: grid.font_size,
        color: fg,
    };
    let (height, clip) = (grid.cell.height, grid.clip);
    let run = TextRun {
        x: at.x,
        y: at.y,
        height,
        text,
        style,
        clip,
    };
    to.text.push_run(to.layer, to.fonts, &run);
}

/// Cells `from` to `to` of `row`, their edges on whole pixels.
fn span(grid: &CellGrid, row: usize, (from, to): (usize, usize)) -> Rect {
    let edge = |start: f32, at: usize, step: f32| (start + at as f32 * step).round();
    let x = edge(grid.x, from, grid.cell.width);
    let y = edge(grid.y, row, grid.cell.height);
    let right = edge(grid.x, to, grid.cell.width);
    let bottom = edge(grid.y, row + 1, grid.cell.height);
    Rect::new(x, y, right - x, bottom - y)
}
