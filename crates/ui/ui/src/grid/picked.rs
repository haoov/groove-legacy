//! `mi` and `ma` on a pane of the grid: a value or an item selected.

use groove_types::Timestamp;
use groove_ui_kit::grid::motion;
use groove_ui_kit::grid::search::cells_of;

use super::{Blocks, Grid};
use crate::hit::Target;
use crate::keymap::Piece;

/// What an object selects: the cursor's row and cell, the anchor's, and whether it holds whole rows.
pub(crate) struct Picked {
    pub row: usize,
    pub col: usize,
    pub anchor: (usize, usize),
    pub rows: bool,
}

/// The object `piece` on or after cell `col` of row `at`; `None` when there is none.
pub(crate) fn picked<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, col): (usize, usize),
    (inner, piece): (bool, Piece),
    laid: (usize, Timestamp),
) -> Option<Picked> {
    match piece {
        Piece::Item => item(grid, at, inner),
        Piece::Value => value(grid, (at, col), inner, laid),
        Piece::Pair(_) | Piece::Block => None,
    }
}

/// The cell under `col` or the next one: its letters, and its blanks after with `ma`.
fn value<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, col): (usize, usize),
    inner: bool,
    laid: (usize, Timestamp),
) -> Option<Picked> {
    let row = grid.line(at)?.0;
    let cells = cells_of(row, laid);
    let lettered = |(from, to): &(usize, usize)| {
        let held = cells.get(*from..(*to).min(cells.len())).unwrap_or_default();
        held.iter().any(|one| !one.is_whitespace() && *one != '\0')
    };
    let fields: Vec<_> = motion::fields(row).into_iter().filter(lettered).collect();
    let here = fields.iter().position(|(_, to)| *to > col)?;
    let (from, to) = fields[here];
    let end = match inner {
        true => to,
        false => fields.get(here + 1).map_or(laid.0.max(to), |one| one.0),
    };
    Some(Picked {
        row: at,
        col: motion::lead(&cells, end - 1).max(from),
        anchor: (at, from),
        rows: false,
    })
}

/// The rows of the item row `at` stands in; `mi` leaves its head out.
fn item<B: Blocks<Target = Target>>(grid: &Grid<B>, at: usize, inner: bool) -> Option<Picked> {
    let (block, item, _) = grid.key_at(at)?;
    let same = |row: usize| {
        grid.key_at(row)
            .is_some_and(|(b, i, _)| (b, i) == (block, item))
    };
    let mut top = at;
    while top > 0 && same(top - 1) {
        top -= 1;
    }
    let mut foot = at;
    while same(foot + 1) {
        foot += 1;
    }
    let headed = grid.key_at(top).is_some_and(|one| one.2 == 0);
    if inner && headed && foot > top {
        top += 1;
    }
    Some(Picked {
        row: foot,
        col: 0,
        anchor: (top, 0),
        rows: true,
    })
}
