//! What the board panel remembers between frames.

use std::collections::BTreeMap;

use groove_ui_kit::widgets::{Field, sort_clicked};

use crate::columns::Widths;

use super::List;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct BoardUi {
    /// The panel stands over the session.
    pub open: bool,
    pub list: List,
    /// The row the keys stand on, in the order drawn.
    pub selected: Option<usize>,
    /// How far the list is scrolled, in pixels.
    pub scroll: f32,
    /// The find row over the table, and whether it has the keys.
    pub find: Option<Find>,
    /// The line a carried task would land on.
    pub drop: Option<usize>,
    /// Each list's header sort: the column and whether downwards; none keeps the list's own order.
    pub sorts: BTreeMap<List, (usize, bool)>,
    /// Each list's dragged column widths.
    pub widths: BTreeMap<List, Widths>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Find {
    pub query: Field,
    pub typing: bool,
}

impl BoardUi {
    /// The panel on `list`, its row, scroll and find let go.
    pub fn show(&mut self, list: List) {
        (self.list, self.selected, self.scroll) = (list, None, 0.0);
        (self.find, self.drop) = (None, None);
    }

    /// The words the find row narrows the rows by.
    pub fn query(&self) -> &str {
        self.find.as_ref().map_or("", |one| one.query.text())
    }

    /// The header sort of the list shown.
    pub fn sort(&self) -> Option<(usize, bool)> {
        self.sorts.get(&self.list).copied()
    }

    /// A click on header `column` of the list shown, as the Kubernetes list takes one.
    pub fn clicked(&mut self, column: usize) {
        match sort_clicked(self.sort(), column) {
            Some(sort) => self.sorts.insert(self.list, sort),
            None => self.sorts.remove(&self.list),
        };
    }
}
