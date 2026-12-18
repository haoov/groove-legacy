//! A table column's edge dragged: which table it widens, and the width it follows.

use std::collections::BTreeMap;

use groove_ui_kit::base::ctx::Metrics;

use crate::views::board::List;
use crate::{Held, Ui};

/// Each column's dragged width, by its label.
pub type Widths = BTreeMap<String, f32>;

/// A column's edge held: its table, its label, where the press was, and its width then.
#[derive(Debug, Clone, PartialEq)]
pub struct Dragged {
    pub table: Columns,
    pub label: String,
    pub from: f32,
    pub width: f32,
}

/// The table whose column widths a drag writes.
#[derive(Debug, Clone, PartialEq)]
pub enum Columns {
    /// The Kubernetes list of one kind, its widths in cells.
    Kind(String),
    /// An object's own tab, its widths in cells.
    Tab,
    /// One of the board's lists, its widths in cells.
    Board(List),
}

/// The column's edge held, at the width its header was drawn.
pub(crate) fn hold(ui: &mut Ui, table: Columns, label: String, (from, width): (f32, f32)) {
    ui.held = Some(Held::Column(Dragged {
        table,
        label,
        from,
        width,
    }));
}

/// The held column follows the pointer, never narrower than a mark.
pub(crate) fn dragged(ui: &mut Ui, x: f32, metrics: Metrics) {
    let Some(Held::Column(drag)) = ui.held.clone() else {
        return;
    };
    let least = metrics.tokens().icon * 2.0;
    let width = (drag.width + x - drag.from).max(least);
    let held = &mut ui.session.resources;
    let cells = (width / metrics.cell.width).round().max(1.0);
    let (widths, width) = match drag.table {
        Columns::Kind(kind) => (held.widths.entry(kind).or_default(), cells),
        Columns::Tab => (&mut *held.tab_widths, cells),
        Columns::Board(list) => (ui.board.widths.entry(list).or_default(), cells),
    };
    widths.insert(drag.label, width);
}
