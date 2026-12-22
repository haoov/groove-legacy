//! The rows in the order of one column: a number or an age by its value, anything else as text.
//! The order is kept between frames while the rows, the search and the sort stay the same.

use std::cell::RefCell;
use std::rc::Rc;

use groove_controllers::AppState;
use groove_types::{ObjectRow, WatchKey};

use super::plan::Plan;
use crate::views::session::resources::scope::{self, ResourcesUi};

/// What an order was built for: each key at its revision, the search, the sort.
#[derive(Debug, Clone, PartialEq)]
struct Stamp {
    keys: Vec<(WatchKey, u64)>,
    search: String,
    sort: Option<(String, bool)>,
}

/// Each row by its key's place and its own.
type Order = Rc<Vec<(usize, usize)>>;

/// The last order built, and how many were built before it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Kept {
    kept: RefCell<Option<(Stamp, Order)>>,
    built: std::cell::Cell<u64>,
}

impl Kept {
    /// The order for this frame, built again only when what it was built for moved; and its build.
    pub(super) fn of(
        &self,
        app: &AppState,
        (keys, search, sort): (&[WatchKey], &str, Option<&(String, bool)>),
        build: impl FnOnce() -> Vec<(usize, usize)>,
    ) -> (Order, u64) {
        let revision =
            |key: &WatchKey| app.cluster.store.watched(key).map_or(0, |one| one.revision);
        let stamp = Stamp {
            keys: keys
                .iter()
                .map(|key| (key.clone(), revision(key)))
                .collect(),
            search: search.to_string(),
            sort: sort.cloned(),
        };
        let mut kept = self.kept.borrow_mut();
        if let Some((at, order)) = kept.as_ref()
            && *at == stamp
        {
            return (order.clone(), self.built.get());
        }
        let order = Rc::new(build());
        *kept = Some((stamp, order.clone()));
        self.built.set(self.built.get() + 1);
        (order, self.built.get())
    }
}

/// The column `sort` names, and whether downwards.
fn mark(plan: &Plan, sort: Option<&(String, bool)>) -> Option<(usize, bool)> {
    let (label, descending) = sort?;
    let column = plan.labels.iter().position(|one| one == label)?;
    Some((column, *descending))
}

/// The rows ordered by the column `sort` names, each cell read once; `at` is each row, aligned.
pub(super) fn sorted<'a>(
    rows: Vec<(usize, usize)>,
    at: &[(&'a WatchKey, &'a ObjectRow)],
    plan: &Plan,
    sort: Option<&(String, bool)>,
) -> Vec<(usize, usize)> {
    let Some((column, descending)) = mark(plan, sort) else {
        return rows;
    };
    let named = usize::from(plan.clusters) + usize::from(plan.namespaces);
    let text = |(key, row): &(&'a WatchKey, &'a ObjectRow)| -> &'a str {
        match (column, plan.clusters) {
            (0, true) => key.context.as_str(),
            (at, _) if at < named => row.namespace.as_deref().unwrap_or_default(),
            (at, _) => {
                let cell = plan.shown[at - named];
                row.cells.get(cell).map_or("", String::as_str)
            }
        }
    };
    let texts: Vec<&str> = at.iter().map(text).collect();
    let cell = column.checked_sub(named).map(|one| plan.shown[one]);
    let values: Vec<Option<f64>> = at
        .iter()
        .zip(&texts)
        .map(|((_, row), one)| born(row, cell).or_else(|| groove_types::cell_value(one)))
        .collect();
    let places = groove_ui_kit::widgets::ranked(&texts, &values, descending);
    places.into_iter().map(|at| rows[at]).collect()
}

/// An age's place in the order: the later it counts from, the younger.
fn born(row: &ObjectRow, cell: Option<usize>) -> Option<f64> {
    let cell = cell?;
    let aged = row
        .aging
        .iter()
        .find(|one| one.cell == cell && one.lead.is_none())?;
    Some(-(aged.born().seconds() as f64))
}

/// Every row whose name holds every name word: by the column picked, else the best match first.
pub(super) fn ordered(
    app: &AppState,
    keys: &[WatchKey],
    held: &ResourcesUi,
) -> Vec<(usize, usize)> {
    let (_, names) = scope::search(held);
    let mut found = Vec::new();
    for (place, key) in keys.iter().enumerate() {
        let Some(watched) = app.cluster.store.watched(key) else {
            continue;
        };
        for (at, row) in watched.rows.iter().enumerate() {
            let scores = names
                .iter()
                .map(|word| groove_types::sought(&row.name, word));
            if let Some(score) = scores
                .map(|one| one.map(|found| found.score))
                .sum::<Option<i32>>()
            {
                found.push(((place, at), score));
            }
        }
    }
    if held.sort.is_none() && !names.is_empty() {
        found.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
    }
    let found: Vec<(usize, usize)> = found.into_iter().map(|(at, _)| at).collect();
    let rows = super::resolved(app, keys, &found);
    let plan = super::plan::plan(app, keys, &rows);
    sorted(found, &rows, &plan, held.sort.as_ref())
}
