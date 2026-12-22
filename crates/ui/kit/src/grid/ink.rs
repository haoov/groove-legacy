//! What colours a span: a role of the theme, or a terminal's own pen.

use crate::base::style::Role;
use crate::widgets::CellRow;
use groove_gfx::Rect;
use groove_types::{Rgb, ScreenCell};
use unicode_width::UnicodeWidthChar;

use super::overlay::Marks;
use super::row::{Row, RowKey};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ink {
    Role(Role),
    Pen(Pen),
    /// A syntax colour of the theme, as code and logs are coloured.
    Capture(groove_types::Capture),
}

impl Ink {
    /// The role it is drawn in where a pen cannot be.
    pub fn role(self) -> Role {
        match self {
            Ink::Role(role) => role,
            Ink::Pen(_) | Ink::Capture(_) => Role::Text,
        }
    }
}

/// A terminal cell's colours and weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pen {
    pub fg: Rgb,
    pub bg: Option<Rgb>,
    pub bold: bool,
}

/// The cells `row`'s pens print, at `line`, with what `all` marks on `key`.
pub fn cell_row<T: Clone>(
    line: Rect,
    (row, key): (&Row<T>, Option<RowKey>),
    all: &Marks<T>,
) -> CellRow {
    let marks = &all.cells;
    let mut cells = pens(row);
    let on = |one: &RowKey| Some(*one) == key;
    let cursor = marks.cursor.filter(|(at, ..)| on(at));
    if let Some((_, col, _)) = cursor {
        padded(&mut cells, col + 1);
    }
    let selected = marks.selected.iter().find(|(at, _)| on(at));
    let found = all.found.iter().filter(|(at, ..)| on(at));
    CellRow {
        at: (line.x, line.y),
        cells,
        selected: selected.map(|(_, cols)| *cols),
        cursor: cursor.map(|(_, col, solid)| (col, solid)),
        found: found
            .map(|(_, cols, standing)| (*cols, *standing))
            .collect(),
    }
}

/// The cells `row`'s pens print, a wide letter followed by its spacer.
fn pens<T>(row: &Row<T>) -> Vec<ScreenCell> {
    let mut cells = Vec::new();
    for span in &row.spans {
        let Ink::Pen(pen) = span.ink else {
            continue;
        };
        for ch in span.text.chars() {
            let cell = ScreenCell {
                ch,
                fg: pen.fg,
                bg: pen.bg,
                bold: pen.bold,
                spacer: false,
            };
            cells.push(cell);
            if ch.width() == Some(2) {
                cells.push(ScreenCell {
                    ch: ' ',
                    spacer: true,
                    ..cell
                });
            }
        }
    }
    cells
}

/// `cells` grown with blanks in the last cell's pen to at least `wide`.
fn padded(cells: &mut Vec<ScreenCell>, wide: usize) {
    let Some(last) = cells.last().copied().filter(|_| wide > cells.len()) else {
        return;
    };
    let blank = ScreenCell {
        ch: ' ',
        bg: None,
        spacer: false,
        ..last
    };
    cells.resize(wide, blank);
}
