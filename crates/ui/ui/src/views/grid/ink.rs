//! What colours a span: a role of the theme, or a terminal's own pen.

use groove_gfx::Rect;
use groove_types::{Rgb, ScreenCell};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::CellRow;
use unicode_width::UnicodeWidthChar;

use super::overlay::Cells;
use super::row::{Row, RowKey};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Ink {
    Role(Role),
    Pen(Pen),
    /// A syntax colour of the theme, as code and logs are coloured.
    Capture(groove_types::Capture),
}

impl Ink {
    /// The role it is drawn in where a pen cannot be.
    pub(crate) fn role(self) -> Role {
        match self {
            Ink::Role(role) => role,
            Ink::Pen(_) | Ink::Capture(_) => Role::Text,
        }
    }
}

/// A terminal cell's colours and weight.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pen {
    pub fg: Rgb,
    pub bg: Option<Rgb>,
    pub bold: bool,
}

/// The cells `row`'s pens print, at `line`, with the cursor and the selection `cells` marks on `key`.
pub(crate) fn cell_row(line: Rect, (row, key): (&Row, Option<RowKey>), marks: &Cells) -> CellRow {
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
    let on = |one: &RowKey| Some(*one) == key;
    let cursor = marks.cursor.filter(|(at, ..)| on(at));
    if let (Some((_, col, _)), Some(last)) = (cursor, cells.last().copied()) {
        let blank = ScreenCell {
            ch: ' ',
            bg: None,
            spacer: false,
            ..last
        };
        cells.resize(cells.len().max(col + 1), blank);
    }
    let selected = marks.selected.iter().find(|(at, _)| on(at));
    CellRow {
        at: (line.x, line.y),
        cells,
        selected: selected.map(|(_, cols)| *cols),
        cursor: cursor.map(|(_, col, solid)| (col, solid)),
    }
}
