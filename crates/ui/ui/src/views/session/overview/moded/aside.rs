//! The Overview's sidebar on the grid: the task's fields, the clusters the session holds.

use groove_controllers::AppState;
use groove_ui_kit::base::style::Role;

use super::super::{clusters, task};
use crate::views::grid::{Itemed, Row, key_of};
use crate::views::session::aside::rows::{cap, fact};

/// The blocks: the task's fields, the clusters.
const FIELDS: u64 = 0x4649_454c;
const CLUSTERS: u64 = 0x434c_5553;

/// The stamps of what the rows read.
pub(crate) fn stamp(app: &AppState) -> u64 {
    let read = (app.task.tasks.stamp(), app.session.selected_stamp());
    key_of((read, app.config.revision))
}

pub(crate) fn blocks(app: &AppState, _cols: usize) -> Vec<(u64, Itemed<'_>)> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(one) = app.task.worked(&open.session) {
        let mut said = vec![("source", one.short_id.clone(), Role::Text)];
        said.extend(task::said(one));
        let field = |(name, value, role): (&str, String, Role)| {
            (key_of(name), vec![fact(name, value, role)])
        };
        out.push((FIELDS, said.into_iter().map(field).collect()));
    }
    let contexts = crate::views::session::resources::contexts(open);
    if contexts.is_empty() {
        return out;
    }
    let head = vec![Row::blank(), cap("clusters", contexts.len())];
    let mut items = vec![(key_of("clusters"), head)];
    for context in contexts {
        let hue = app.config.cluster(context).map(|one| one.hue);
        let on = open.clusters.iter().filter(|one| one.context == context);
        let names: Vec<Option<&str>> = on.map(|one| one.namespace.as_deref()).collect();
        items.push((key_of(context), vec![clusters::row((context, hue), &names)]));
    }
    out.push((CLUSTERS, items));
    out
}
