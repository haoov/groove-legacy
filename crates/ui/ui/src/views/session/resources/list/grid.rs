//! The list on the character grid: a header row, then a row an object, each column whole cells.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_types::{ObjectRow, WatchKey};
use groove_ui_kit::base::style::Role;

use super::cells;
use super::plan::Plan;
use crate::columns::Widths;
use crate::grid::table::by_label;
use crate::grid::{Blocks, Cached, Field, Row, Table, key_of};
use crate::hit::Target;
use crate::views::session::resources::ObjectView;

/// The objects listed, a row each, and what lays their rows out.
pub(crate) struct Listed<'a> {
    pub(super) keys: Vec<WatchKey>,
    /// Each key's rows, as the store holds them.
    pub(super) shelves: Vec<&'a [ObjectRow]>,
    pub(super) order: Rc<Vec<(usize, usize)>>,
    pub(super) fitted: Rc<(Plan, Table)>,
    pub(super) names: Vec<&'a str>,
    /// Whether the rows have logs.
    pub(super) logs: bool,
    /// Whether the rows are Applications, which sync.
    pub(super) syncs: bool,
    pub(super) sort: Option<&'a (String, bool)>,
    /// Why the rows are not live, over the header.
    pub(super) failing: Option<&'a str>,
    /// The kind, its count, the contexts and `PIN`, over all.
    pub(super) band: Row<'static>,
    /// Why no row shows, in place of the header and the rows.
    pub(super) standing: Option<(String, Role)>,
    pub(super) revision: u64,
    pub(super) app: &'a AppState,
}

impl<'a> Listed<'a> {
    /// The rows pinned over the objects: the band, why they are not live, then the header.
    pub(super) fn head(&self) -> Vec<Row<'a>> {
        let mut out = vec![self.band.clone()];
        if let Some((said, role)) = &self.standing {
            out.push(Field::state(said.clone(), *role).row());
            return out;
        }
        if let Some(why) = self.failing {
            let said = format!("not live: {why} · trying again");
            out.push(Field::state(said, Role::Warn).row());
        }
        let table = &self.fitted.1;
        let sort = self
            .sort
            .and_then(|(label, down)| Some((table.at(label)?, *down)));
        out.push(table.header(sort, &by_label));
        out
    }

    fn one(&self, at: usize) -> Option<(&WatchKey, &'a ObjectRow)> {
        let (place, row) = *self.order.get(at.checked_sub(1)?)?;
        Some((self.keys.get(place)?, self.shelves.get(place)?.get(row)?))
    }
}

impl<'a> Blocks for Listed<'a> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.order.len() + 1
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(match at {
            0 => match self.standing {
                Some(_) => 2,
                None => 2 + usize::from(self.failing.is_some()),
            },
            _ => 1,
        })
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn key(&self, at: usize) -> u64 {
        self.one(at).map_or(at as u64, |(_, row)| key_of(&row.uid))
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        if at == 0 {
            return self.head();
        }
        let Some((key, one)) = self.one(at) else {
            return vec![Row::blank()];
        };
        let (plan, table) = &*self.fitted;
        let said = cells::one(self.app, (key, one), (plan, &self.names));
        let mut row = Row::blank();
        for (cell, (from, cols)) in said.into_iter().zip(table.columns()) {
            row.to(from);
            cells::put(&mut row, cell, cols);
        }
        let uid = &one.uid;
        let show = |view| Target::ResourceShow(uid.clone(), view);
        row.target = Some(Target::ResourceRow(uid.clone()));
        row.enter = Some(show(ObjectView::Describe));
        if self.logs {
            row.acts.push(('l', show(ObjectView::Logs)));
        }
        if self.syncs {
            row.acts.push(('s', Target::ResourceSync(uid.clone())));
        }
        vec![row]
    }
}

/// The list's plan and columns, kept while the rows, the widths and the width hold.
pub(crate) type Fitted = Cached<(Plan, Table)>;

/// Each column as dragged, else fitted, the name taking what is left.
pub(super) fn table(plan: &Plan, dragged: Option<&Widths>, cols: usize) -> Table {
    let named = usize::from(plan.clusters) + usize::from(plan.namespaces);
    let widest = plan
        .samples
        .iter()
        .map(|one| crate::grid::width(one))
        .collect();
    Table::fitted((plan.labels.clone(), widest), (named, dragged), (0, cols))
}
