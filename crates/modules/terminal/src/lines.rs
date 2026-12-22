//! The lines kept above the screen and the screen's own, as one column read a range at a time.

use std::ops::Range;

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::CursorShape;
use groove_types::{AnsiPalette, ScreenCell, Selected};

use crate::screen::convert;
use crate::{Terminal, lock};

/// The terminal's lines as a column: rows count from the oldest line kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shape {
    pub cols: usize,
    /// Lines kept above the screen.
    pub above: usize,
    /// The screen's rows down to its last text or its cursor; all of them on the alternate screen.
    pub used: usize,
    pub cursor: Option<(usize, usize)>,
    pub selected: Vec<Selected>,
    /// The prompt's first row while the shell waits on a line.
    pub prompt: Option<usize>,
    pub alternate: bool,
    /// Moves each time anything it reads or its lines change.
    pub revision: u64,
    /// How many lines left the top of the scrollback: row `r` is line `shed + r` since the start.
    pub shed: u64,
    /// Moves when a line kept above the screen changes in place.
    pub kept: u64,
}

impl Shape {
    /// Every row the column holds in use.
    pub fn len(&self) -> usize {
        self.above + self.used
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Terminal {
    pub fn shape(&self) -> Shape {
        self.apply();
        let term = lock(&self.term);
        let above = term.history_size();
        let content = term.renderable_content();
        let shown = content.mode.contains(TermMode::SHOW_CURSOR)
            && content.cursor.shape != CursorShape::Hidden;
        let at = |line: Line| usize::try_from(line.0 + above as i32).ok();
        let point = content.cursor.point;
        let cursor = shown.then(|| at(point.line).map(|row| (point.column.0, row)));
        let cursor = cursor.flatten();
        let selected = content.selection.map(|held| {
            let rows = at(held.start.line).unwrap_or(0)..=at(held.end.line).unwrap_or(0);
            spans(
                rows,
                (held.start.column.0, held.end.column.0),
                term.columns(),
            )
        });
        let alternate = content.mode.contains(TermMode::ALT_SCREEN);
        Shape {
            cols: term.columns(),
            above,
            used: used(&term, cursor.map(|(_, row)| row), alternate),
            cursor,
            selected: selected.unwrap_or_default(),
            prompt: lock(&self.commands).prompt_line(&term),
            alternate,
            revision: self.revision(),
            shed: self.shed.lines(),
            kept: self.shed.kept(),
        }
    }

    /// The rows in `range`, each a cell a column, with their colours resolved.
    pub fn lines(&self, range: Range<usize>) -> Vec<Vec<ScreenCell>> {
        let palette = *lock(&self.palette);
        let term = lock(&self.term);
        let above = term.history_size() as i32;
        let bottom = term.screen_lines() as i32;
        range
            .map(|row| row as i32 - above)
            .take_while(|line| *line < bottom)
            .map(|line| row_of(&term, Line(line), &palette))
            .collect()
    }
}

fn row_of<L: EventListener>(term: &Term<L>, line: Line, palette: &AnsiPalette) -> Vec<ScreenCell> {
    let row = &term.grid()[line];
    let colors = term.colors();
    (0..term.columns())
        .map(|col| convert(&row[Column(col)], colors, palette))
        .collect()
}

/// The screen's rows in use, counted from its top.
fn used<L: EventListener>(term: &Term<L>, cursor: Option<usize>, alternate: bool) -> usize {
    let rows = term.screen_lines();
    if alternate {
        return rows;
    }
    let above = term.history_size();
    let grid = term.grid();
    let blank = |line: usize| {
        let row = &grid[Line(line as i32)];
        (0..term.columns()).all(|col| row[Column(col)].c == ' ')
    };
    let text = (0..rows).rev().find(|line| !blank(*line));
    let cursor = cursor.and_then(|row| row.checked_sub(above));
    text.max(cursor).map_or(0, |last| last + 1)
}

/// Each row a selection covers, with the columns it takes.
fn spans(
    rows: std::ops::RangeInclusive<usize>,
    (first, last): (usize, usize),
    cols: usize,
) -> Vec<Selected> {
    let (top, foot) = (*rows.start(), *rows.end());
    rows.map(|row| {
        let from = if row == top { first } else { 0 };
        let to = if row == foot {
            (last + 1).min(cols)
        } else {
            cols
        };
        Selected {
            row,
            from: from.min(to),
            to,
        }
    })
    .collect()
}
