//! The row held, on its faint ground; cells set in columns.

use groove_gfx::Rect;
use groove_ui_kit::shape::{Panel, ruled};

use super::row::Span;
use crate::ctx::Ctx;

/// The held row's faint ground and rule.
pub(crate) fn here(ctx: &mut Ctx, line: Rect) {
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
    ruled(ctx, line, ctx.styles.here());
}

/// Each row's cells padded to their column's widest, two cells apart; the last left as it is.
pub(crate) fn tabled<'a>(rows: Vec<Vec<Span<'a>>>) -> Vec<Vec<Span<'a>>> {
    let mut wide: Vec<usize> = Vec::new();
    for row in &rows {
        for (at, cell) in row.iter().enumerate() {
            match wide.get_mut(at) {
                Some(one) => *one = (*one).max(cell.width()),
                None => wide.push(cell.width()),
            }
        }
    }
    let padded = |row: Vec<Span<'a>>| {
        let last = row.len().saturating_sub(1);
        let mut out = Vec::with_capacity(row.len() * 2);
        for (at, cell) in row.into_iter().enumerate() {
            let pad = wide[at] - cell.width() + 2;
            out.push(cell);
            if at < last {
                out.push(Span::gap(pad));
            }
        }
        out
    };
    rows.into_iter().map(padded).collect()
}
