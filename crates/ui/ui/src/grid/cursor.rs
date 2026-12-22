//! NORMAL's block cursor on a pane: its cell on the row held, where a motion takes it, what it selects.

use groove_controllers::AppState;
use groove_types::Timestamp;
use groove_ui_kit::grid::motion::{self, Word};
use groove_ui_kit::grid::search::cells_of;

use super::overlay::Marks;
use super::{Blocks, Grid, Pane, Place, Row};
use crate::Ui;
use crate::hit::Target;
use crate::keymap::Normal;

/// Where a motion takes the cursor: its row, its cell, and the selection's other end on that row.
pub(crate) struct Moved {
    pub row: usize,
    pub col: usize,
    pub anchor: Option<usize>,
}

/// The cell after the letter on `col`, past a wide letter's second cell.
fn past(cells: &[char], col: usize) -> usize {
    col + 1 + usize::from(cells.get(col + 1) == Some(&'\0'))
}

/// The rows the selection spans, from the anchor to the cursor on row `at`, with the cells it holds on each.
pub(crate) fn spans<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, place): (usize, &Place),
    laid: (usize, Timestamp),
) -> Vec<(usize, (usize, usize))> {
    let Some((row, _)) = grid.line(at) else {
        return Vec::new();
    };
    let cells = cells_of(row, laid);
    let col = motion::lead(&cells, place.col);
    let whole = (0, laid.0.max(1));
    let other = place
        .anchor
        .and_then(|(on, from)| Some((grid.find(on)?, from)));
    let Some((other, from)) = other else {
        let one = if place.rows {
            whole
        } else {
            (col, past(&cells, col))
        };
        return vec![(at, one)];
    };
    let (top, foot) = (at.min(other), at.max(other));
    if place.rows {
        return (top..=foot).map(|one| (one, whole)).collect();
    }
    if other == at {
        return vec![(at, (from.min(col), past(&cells, from.max(col))))];
    }
    let (top_col, foot_col) = if other < at { (from, col) } else { (col, from) };
    let foot_cells = match foot == at {
        true => cells,
        false => grid
            .line(foot)
            .map_or_else(Vec::new, |one| cells_of(one.0, laid)),
    };
    let cut = |one: usize| match one {
        _ if one == top => (top_col, whole.1),
        _ if one == foot => (0, past(&foot_cells, foot_col)),
        _ => whole,
    };
    (top..=foot).map(|one| (one, cut(one))).collect()
}

/// The letters the selection holds, a line a row.
pub(crate) fn said<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, place): (usize, &Place),
    laid: (usize, Timestamp),
) -> String {
    let (spans, rows) = (spans(grid, (at, place), laid), place.rows);
    let lines: Vec<String> = spans
        .iter()
        .filter_map(|(at, (from, to))| {
            let cells = cells_of(grid.line(*at)?.0, laid);
            let cells = &cells[(*from).min(cells.len())..(*to).min(cells.len())];
            Some(cells.iter().filter(|one| **one != '\0').collect())
        })
        .collect();
    if let ([one], false) = (lines.as_slice(), rows) {
        return one.clone();
    }
    let blank = |one: &&String| one.trim().is_empty();
    let lead = |one: &String| one.chars().take_while(|c| c.is_whitespace()).count();
    let indent = match rows {
        true => lines.iter().filter(|one| !blank(one)).map(lead).min(),
        false => None,
    };
    let cut = |one: &String| one.chars().skip(indent.unwrap_or(0)).collect::<String>();
    let cut: Vec<String> = lines
        .iter()
        .map(|one| cut(one).trim_end().to_string())
        .collect();
    cut.join("\n")
}

/// The block and the selection pane `P` draws while its region has the keys in NORMAL or VISUAL.
pub(crate) fn marked<P: Pane>(
    (app, ui): (&AppState, &Ui),
    (grid, held): (&Grid<P::Blocks<'_>>, Option<usize>),
    laid: (usize, Timestamp),
    marks: &mut Marks,
) {
    let keyed = P::CURSOR.is_some_and(|one| one == ui.region(app));
    if !keyed || !ui.key_mode(app).commands() {
        return;
    }
    let Some((at, key)) = held.and_then(|at| Some((at, grid.key_at(at)?))) else {
        return;
    };
    let Some((row, _)) = grid.line(at) else {
        return;
    };
    let col = motion::lead(&cells_of(row, laid), P::place(ui).col);
    let spans = spans(grid, (at, P::place(ui)), laid);
    let wide = spans.len() > 1 || spans.first().is_some_and(|(_, (from, to))| to - from > 1);
    match row.inked() {
        true => marks.cells.cursor = Some((key, col, true)),
        false => marks.cells.block = Some((key, col)),
    }
    if wide || row.inked() {
        let keyed = spans
            .into_iter()
            .filter_map(|(at, cols)| Some((grid.key_at(at)?, cols)));
        marks.cells.selected = keyed.collect();
    }
}

/// Where `act` takes the cursor from cell `col` of row `at`; `None` when it is no cursor motion.
pub(crate) fn moved<B: Blocks<Target = Target>>(
    act: Normal,
    grid: &Grid<B>,
    (at, col): (usize, usize),
    laid: (usize, Timestamp),
) -> Option<Moved> {
    let row = grid.line(at)?.0;
    let cells = cells_of(row, laid);
    let col = motion::lead(&cells, col);
    let last = motion::lead(&cells, usize::MAX);
    let stay = |col| {
        Some(Moved {
            row: at,
            col,
            anchor: None,
        })
    };
    match act {
        Normal::Field(on) => {
            let from = column(row, col, on);
            let to = field(row, from).map_or(from, |one| one.1 - 1);
            Some(Moved {
                row: at,
                col: from,
                anchor: Some(to),
            })
        }
        Normal::Left => stay(motion::lead(&cells, col.saturating_sub(1))),
        Normal::Right => stay(motion::lead(&cells, (col + 1).max(past(&cells, col)))),
        Normal::LineStart => stay(0),
        Normal::FirstLetter => stay(motion::first_letter(&cells)),
        Normal::LineEnd => stay(last),
        Normal::Sought(seek, letter) => {
            let to = motion::sought(&cells, col, (seek, letter))?;
            Some(Moved {
                row: at,
                col: to,
                anchor: Some(col),
            })
        }
        Normal::Word(word) => worded(grid, (at, &cells, col), word, laid),
        _ => None,
    }
}

/// The column of a table's row whose cells hold `col`.
fn field(row: &Row, col: usize) -> Option<(usize, usize)> {
    let fields = motion::fields(row);
    fields
        .into_iter()
        .find(|(from, to)| (*from..*to).contains(&col))
}

/// The first cell of the table's column after or before the one `col` stands in.
fn column(row: &Row, col: usize, on: bool) -> usize {
    let here = field(row, col).map_or(col, |one| one.0);
    let mut fields = motion::fields(row).into_iter().map(|one| one.0);
    let to = match on {
        true => fields.find(|from| *from > col),
        false => fields.rev().find(|from| *from < here),
    };
    to.unwrap_or(here)
}

/// `w e b` on the row, or on the next row's first word or the last row's last at its end.
fn worded<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, cells, col): (usize, &[char], usize),
    word: Word,
    laid: (usize, Timestamp),
) -> Option<Moved> {
    if let Some((anchor, to)) = motion::word(cells, col, word) {
        return Some(Moved {
            row: at,
            col: to,
            anchor: Some(anchor),
        });
    }
    let back = word == Word::Back;
    let next = if back { at.checked_sub(1)? } else { at + 1 };
    let next = grid.stop(next.min(grid.len().checked_sub(1)?), !back);
    if next == at {
        return None;
    }
    let cells = cells_of(grid.line(next)?.0, laid);
    let (anchor, to) = motion::reached(&cells, word).unwrap_or((0, 0));
    Some(Moved {
        row: next,
        col: to,
        anchor: Some(anchor),
    })
}
