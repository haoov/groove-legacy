//! The character grid's cells: one character's width and a span of cells.

use groove_gfx::{Edges, Rect};

use crate::ctx::Ctx;

/// The cells `text` takes on the grid: two for a wide character.
pub(crate) fn width(text: &str) -> usize {
    match text.bytes().all(|byte| (b' '..=b'~').contains(&byte)) {
        true => text.len(),
        false => unicode_width::UnicodeWidthStr::width(text),
    }
}

/// Each row a line with no tab takes at `cols` cells a row, cut on whole characters: its bytes,
/// and the cell a wide character from the row before runs into.
pub(crate) fn rows_of(
    text: &str,
    cols: usize,
) -> impl Iterator<Item = (std::ops::Range<usize>, usize)> + '_ {
    let wrap = Wrap::of(text, 1, cols);
    (0..wrap.rows()).map(move |row| {
        let on = wrap.cells(row);
        groove_controllers::workspace_service::bytes_of(text, on)
    })
}

/// The first cell of each row a line takes at `cols` cells a row, no wide character split.
pub(crate) struct Wrap {
    cols: usize,
    starts: Vec<usize>,
}

impl Wrap {
    /// The rows of `text`, its tabs `width` cells apart.
    pub(crate) fn of(text: &str, width: usize, cols: usize) -> Self {
        let mut starts = vec![0];
        groove_controllers::workspace_service::breaks(text, width, cols, |one| starts.push(one));
        Self {
            cols: cols.max(1),
            starts,
        }
    }

    pub(crate) fn rows(&self) -> usize {
        self.starts.len()
    }

    /// The cells row `part` shows; the last row runs as far as a row holds.
    pub(crate) fn cells(&self, part: usize) -> std::ops::Range<usize> {
        let part = part.min(self.starts.len() - 1);
        let from = self.starts[part];
        let to = self.starts.get(part + 1).copied();
        from..to.unwrap_or_else(|| from.saturating_add(self.cols))
    }

    /// The row cell `at` of the line stands on, and its cell inside that row.
    pub(crate) fn at(&self, at: usize) -> (usize, usize) {
        let part = self
            .starts
            .partition_point(|one| *one <= at)
            .saturating_sub(1);
        (part, at - self.starts[part])
    }
}

/// One character's width on the grid.
pub(crate) fn cell(ctx: &Ctx) -> f32 {
    ctx.cell.width
}

/// The `wide` cells of `line` from cell `from`.
pub(crate) fn cells(ctx: &mut Ctx, line: Rect, at: (usize, usize)) -> Rect {
    sized(line, cell(ctx), at)
}

/// The `wide` cells of `line` from cell `from`, each `cell` wide.
pub(crate) fn sized(line: Rect, cell: f32, (from, wide): (usize, usize)) -> Rect {
    let left = (from as f32 * cell).min(line.w);
    let right = (line.w - left - wide as f32 * cell).max(0.0);
    line.pad(Edges {
        left,
        right,
        ..Edges::all(0.0)
    })
}
