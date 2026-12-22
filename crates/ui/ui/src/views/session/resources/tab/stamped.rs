//! The stamps an object's tab reads apart: its Helm release's, and each resource's health.

use groove_controllers::AppState;
use groove_controllers::cluster_service::Named;
use groove_types::AppResource;

use super::super::around::{helm_release, lineage};
use super::super::opened::{Link, Opened};
use super::filters;
use crate::grid::key_of;
use crate::grid::sheet::Stamps;

/// The blocks, and the columns' widths of the resources' rows; none while syncing.
pub(super) type Built<'a> = (Vec<(u64, crate::grid::Itemed<'a>)>, Vec<usize>);

pub(super) fn drifted(one: &AppResource) -> String {
    groove_types::drift_path(&one.kind, one.namespace.as_deref(), &one.name)
}

/// The Helm release the object stands in, when one names it.
pub(super) fn release(app: &AppState, link: &Link) -> Option<Named> {
    let object = link.read(app)?;
    let (namespace, name) = helm_release(object, &lineage(app, link, object))?;
    Some((link.context.clone(), namespace, name))
}

/// Each resource row's stamp: what the rows read but the health, its own health, the columns.
pub(super) fn resources(app: &AppState, tab: &Opened, (base, wide): (u64, &[usize])) -> Stamps {
    let Some(((part, _), _)) = filters::read(app, tab).filter(|_| !wide.is_empty()) else {
        return Stamps::new();
    };
    let (trees, named) = (&app.cluster.store.trees, tab.link.pod());
    let stamp = |one: &AppResource| key_of((base, trees.health_stamp(&named, one), wide));
    let item = |one: &AppResource| {
        let at = (key_of(one.kind.as_str()), key_of(drifted(one)));
        (at, stamp(one))
    };
    part.resources.iter().map(item).collect()
}
