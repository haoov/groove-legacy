//! The list on the character grid: a header row, then a row an object, each column whole cells.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_types::{ObjectRow, WatchKey};
use groove_ui_kit::base::style::Role;

use super::cells;
use super::plan::Plan;
use crate::columns::Widths;
use crate::hit::Target;
use crate::views::grid::columned::{self, GAP};
use crate::views::grid::{Blocks, Ground, Row, Span, key_of};
use crate::views::session::resources::ObjectView;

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
    pub(super) sort: Option<&'a (String, bool)>,
    /// Why the rows are not live, over the header.
    pub(super) failing: Option<&'a str>,
    pub(super) app: &'a AppState,
}

impl<'a> Listed<'a> {
    /// The rows pinned over the objects: why they are not live, then the header.
    pub(super) fn head(&self) -> Vec<Row<'a>> {
        let failing = self.failing.map(|why| {
            let said = format!("not live: {why} · trying again");
            Row::of(vec![Span::thin(said, Role::Warn)])
        });
        let header = (&self.plan.labels[..], &self.wide[..]);
        let mut out: Vec<Row> = failing.into_iter().collect();
        out.push(columned::header(Row::blank(), header, self.sort));
        out
    }

    fn one(&self, at: usize) -> Option<(&WatchKey, &'a ObjectRow)> {
        let (place, row) = *self.order.get(at.checked_sub(1)?)?;
        Some((self.keys.get(place)?, self.shelves.get(place)?.get(row)?))
    }
}

impl<'a> Blocks for Listed<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.order.len() + 1
    }

    fn size(&self, at: usize) -> usize {
        match at {
            0 => 1 + usize::from(self.failing.is_some()),
            _ => 1,
        }
    }

    fn key(&self, at: usize) -> u64 {
        self.one(at).map_or(at as u64, |(_, row)| key_of(&row.uid))
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        if at == 0 {
            return self.head();
        }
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
pub(super) fn widths(plan: &Plan, dragged: Option<&Widths>, cols: usize) -> Vec<usize> {
    let named = usize::from(plan.clusters) + usize::from(plan.namespaces);
    let widest = plan.samples.iter().map(|one| one.chars().count()).collect();
    columned::widths((&plan.labels, widest), (named, dragged), cols)
}
