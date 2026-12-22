//! The character grid's cells: one character's width and a span of cells.

use groove_gfx::{Edges, Rect};

use crate::base::ctx::{App, Ctx};

/// The cells `text` takes on the grid: two for a wide character.
pub fn width(text: &str) -> usize {
    match text.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
        true => text.len(),
        false => unicode_width::UnicodeWidthStr::width(text),
    }
}

/// One character's width on the grid.
pub fn cell<A: App>(ctx: &Ctx<'_, A>) -> f32 {
    ctx.cell.width
}

/// The `wide` cells of `line` from cell `from`.
pub fn cells<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, at: (usize, usize)) -> Rect {
    sized(line, cell(ctx), at)
}

/// The `wide` cells of `line` from cell `from`, each `cell` wide.
pub fn sized(line: Rect, cell: f32, (from, wide): (usize, usize)) -> Rect {
    let left = (from as f32 * cell).min(line.w);
    let right = (line.w - left - wide as f32 * cell).max(0.0);
    line.pad(Edges {
        left,
        right,
        ..Edges::all(0.0)
    })
}
