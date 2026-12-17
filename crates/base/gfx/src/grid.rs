//! A cell grid drawn as one batch: the terminal and the code surface.

use crate::fonts::CellSize;
use crate::quads::QuadPass;
use crate::text::TextPass;
use crate::{CellGrid, Fonts, Rect, Size, boxdraw};

/// Backgrounds and box glyphs as quads, the rest one glyph per cell.
pub(crate) fn push_grid(
    layer: usize,
    grid: &CellGrid,
    quads: &mut QuadPass,
    text: &mut TextPass,
    fonts: &mut Fonts,
    size: Size,
) {
    for (col, row, c) in grid.iter() {
        let (x, y, cell) = snapped(grid, col, row);
        if !c.bg.is_transparent() {
            let rect = Rect::new(x, y, cell.width, cell.height);
            quads.push(layer, rect, c.bg, 1.0, grid.clip, size);
        }
        if c.is_blank() {
            continue;
        }
        match boxdraw::quads(c.ch, x, y, cell.width, cell.height, grid.font_size) {
            Some(boxes) => {
                for ([x0, y0, x1, y1], alpha) in boxes {
                    let rect = Rect::new(x0, y0, x1 - x0, y1 - y0);
                    quads.push(layer, rect, c.fg, alpha, grid.clip, size);
                }
            }
            None => text.push_glyph(
                layer,
                fonts,
                boxdraw::plain(c.ch),
                c.bold,
                grid.font_size,
                cell,
                x,
                y,
                c.fg,
                grid.clip,
            ),
        }
    }
}

/// The cell at `col`, `row`, its edges on whole pixels.
fn snapped(grid: &CellGrid, col: usize, row: usize) -> (f32, f32, CellSize) {
    let edge = |from: f32, at: usize, step: f32| (from + at as f32 * step).round();
    let (x, y) = (
        edge(grid.x, col, grid.cell.width),
        edge(grid.y, row, grid.cell.height),
    );
    let width = edge(grid.x, col + 1, grid.cell.width) - x;
    let height = edge(grid.y, row + 1, grid.cell.height) - y;
    (x, y, CellSize { width, height })
}
