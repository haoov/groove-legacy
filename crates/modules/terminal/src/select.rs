//! A selection of the terminal's own: begun at a cell, carried, read back as text.

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::Term;

use crate::{Terminal, lock};

impl Terminal {
    /// A selection begun at a cell: one press, one word, or one line.
    pub fn select_from(&self, cell: (usize, usize), kind: Select) {
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        let side = alacritty_terminal::index::Side::Left;
        let one = Selection::new(kind.own(), point(&term, cell), side);
        term.selection = Some(one.clone());
        *held = Some(one);
        self.moved();
    }

    /// The selection carried to another cell.
    pub fn select_to(&self, cell: (usize, usize)) {
        self.apply();
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        let to = point(&term, cell);
        if let Some(one) = term.selection.as_mut() {
            one.update(to, alacritty_terminal::index::Side::Right);
        }
        *held = term.selection.clone();
        self.moved();
    }

    /// The grid's selection, which scrolls with its text, kept; put back when a repaint drops it.
    pub(crate) fn apply(&self) {
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        match &term.selection {
            Some(now) => *held = Some(now.clone()),
            None => term.selection = held.clone(),
        }
    }

    /// What is selected, or nothing at all.
    pub fn selected(&self) -> Option<String> {
        self.apply();
        lock(&self.term)
            .selection_to_string()
            .filter(|one| !one.is_empty())
    }
}

/// What one press begins: the cells it crosses, the word under it, or its lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Select {
    Cells,
    Word,
    Line,
}

impl Select {
    fn own(self) -> SelectionType {
        match self {
            Select::Cells => SelectionType::Simple,
            Select::Word => SelectionType::Semantic,
            Select::Line => SelectionType::Lines,
        }
    }
}

/// A cell as a point of the grid, its row counted from the oldest line kept.
fn point<L: EventListener>(term: &Term<L>, cell: (usize, usize)) -> Point {
    let row = cell.1 as i32 - term.history_size() as i32;
    let col = cell.0.min(term.columns().saturating_sub(1));
    Point::new(Line(row), Column(col))
}
