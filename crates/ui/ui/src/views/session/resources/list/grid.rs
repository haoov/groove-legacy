//! The list on the character grid: a header row, then a row an object, each column whole cells.

use std::collections::BTreeMap;
use std::rc::Rc;

use groove_controllers::AppState;
use groove_types::{ObjectRow, WatchKey};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Sorted;

use super::cells;
use super::plan::Plan;
use crate::hit::Target;
use crate::views::grid::rule::cut_end;
use crate::views::grid::{Blocks, Ground, Row, Span, key_of};
use crate::views::session::resources::ObjectView;

/// The blank cells between two columns, where the left one's edge drags.
const GAP: usize = 2;
/// The fewest cells the name column keeps.
const LEAST: usize = 12;

/// The objects listed, a row each, and what lays their rows out.
pub(crate) struct Listed<'a> {
    pub(super) keys: Vec<WatchKey>,
    /// Each key's rows, as the store holds them.
    pub(super) shelves: Vec<&'a [ObjectRow]>,
    pub(super) order: Rc<Vec<(usize, usize)>>,
    pub(super) plan: Plan,
    pub(super) wide: Vec<usize>,
    pub(super) names: Vec<&'a str>,
    /// The row a question stands on.
    pub(super) asked: Option<&'a str>,
    /// Whether the rows have logs.
    pub(super) logs: bool,
    /// Whether the rows are Applications, which sync.
    pub(super) syncs: bool,
    pub(super) app: &'a AppState,
}

impl<'a> Listed<'a> {
    fn one(&self, at: usize) -> Option<(&WatchKey, &'a ObjectRow)> {
        let (place, row) = *self.order.get(at)?;
        Some((self.keys.get(place)?, self.shelves.get(place)?.get(row)?))
    }
}

impl<'a> Blocks for Listed<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.order.len()
    }

    fn size(&self, _at: usize) -> usize {
        1
    }

    fn key(&self, at: usize) -> u64 {
        self.one(at).map_or(at as u64, |(_, row)| key_of(&row.uid))
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let Some((key, one)) = self.one(at) else {
            return vec![Row::blank()];
        };
        let said = cells::one(self.app, (key, one), (&self.plan, &self.names));
        let mut row = Row::blank();
        let mut from = 0;
        for (cell, cols) in said.into_iter().zip(&self.wide) {
            row.to(from);
            cells::put(&mut row, cell, *cols);
            from += cols + GAP;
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
        if self.asked == Some(uid.as_str()) {
            row.ground = Ground::Tint(Role::Accent);
        }
        vec![row]
    }
}

/// Each column's cells across `cols`: as dragged, else fitted, the name taking what is left.
pub(super) fn widths(
    plan: &Plan,
    dragged: Option<&BTreeMap<String, f32>>,
    cols: usize,
) -> Vec<usize> {
    let named = usize::from(plan.clusters) + usize::from(plan.namespaces);
    let held = |label: &String| dragged.and_then(|one| one.get(label)).copied();
    let mut wide: Vec<usize> = plan
        .labels
        .iter()
        .zip(&plan.samples)
        .map(|(label, sample)| match held(label) {
            Some(cells) => (cells as usize).max(1),
            None => sample.chars().count().max(label.chars().count() + 2),
        })
        .collect();
    let gaps = GAP * wide.len().saturating_sub(1);
    let others = wide.iter().enumerate().filter(|(at, _)| *at != named);
    let others: usize = others.map(|(_, one)| one).sum();
    if let Some(label) = plan.labels.get(named)
        && held(label).is_none()
    {
        wide[named] = cols.saturating_sub(others + gaps).max(LEAST);
    }
    let room = cols.saturating_sub(gaps);
    let wanted: usize = wide.iter().sum();
    if wanted > room {
        let squeezed = |one: &usize| (one * room / wanted.max(1)).max(1);
        wide = wide.iter().map(squeezed).collect();
    }
    wide
}

/// The labels in capitals, the sorted one lit with its caret; each a sort, its edge a drag.
pub(super) fn header(plan: &Plan, wide: &[usize], sorted: Option<Sorted>) -> Row<'static> {
    let mut row = Row::blank();
    for (column, (label, cols)) in plan.labels.iter().zip(wide).enumerate() {
        let sort = sorted.filter(|one| one.column == column);
        let role = if sort.is_some() {
            Role::Text
        } else {
            Role::Faint
        };
        let (on, end) = (Target::ResourceSort(label.clone()), row.width() + cols);
        let room = cols.saturating_sub(2 * usize::from(sort.is_some()));
        row.push(Span::named(cut_end(label, room), role).on(on.clone()));
        if let Some(sort) = sort {
            let turn = if sort.descending { 0 } else { Mark::UPWARDS };
            let mut caret = Span::icon(Mark::Down, role);
            caret.mark = Some((Mark::Down, turn));
            row.push(Span::gap(1).on(on.clone()))
                .push(caret.on(on.clone()));
        }
        if end > row.width() {
            row.push(Span::gap(end - row.width()).on(on));
        }
        row.push(Span::gap(GAP).on(Target::ResourceEdge(label.clone())));
    }
    row
}
