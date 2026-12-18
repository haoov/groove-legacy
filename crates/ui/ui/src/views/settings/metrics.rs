//! A context's metrics service in Settings › Clusters: the one set, the next one found, and
//! whether the user may read it through the proxy.

use groove_controllers::AppState;
use groove_types::{ClusterChange, ClusterConfig, MetricsService};
use groove_ui_kit::base::style::Role;

use crate::hit::Target;
use crate::views::grid::{Field, Span};

/// The service set, which picks the next one found, and what the access check said.
pub(super) fn cells(app: &AppState, one: &ClusterConfig) -> [Span<'static>; 2] {
    let sought = app.cluster.store.graphs.sought(&one.context);
    let found: &[MetricsService] = match sought.and_then(|s| s.services.as_ref()) {
        Some(Ok(found)) => found,
        _ => &[],
    };
    let set = one.metrics.as_ref();
    let label = set.map_or("none", |one| one.name.as_str());
    let next = next(found, set);
    let pick = Target::ClusterSet(one.context.clone(), ClusterChange::Metrics(next));
    let (said, role) = access(app, one, sought);
    let pick = Field::Pick {
        shown: label.to_string(),
        role: Role::Text,
        target: pick,
    };
    [pick.cell(), Span::thin(said, role)]
}

/// The service found after the one set, none after the last.
fn next(found: &[MetricsService], set: Option<&MetricsService>) -> Option<MetricsService> {
    let at = set.and_then(|one| found.iter().position(|f| f == one));
    match at {
        None => found.first().cloned(),
        Some(at) => found.get(at + 1).cloned(),
    }
}

fn access(
    app: &AppState,
    one: &ClusterConfig,
    sought: Option<&groove_controllers::cluster_service::Sought>,
) -> (String, Role) {
    if app.cluster.store.graphs.seeking(&one.context) {
        return ("looking…".into(), Role::Working);
    }
    let found = sought.and_then(|s| s.services.as_ref());
    match (
        one.metrics.as_ref(),
        sought.and_then(|s| s.allowed.as_ref()),
        found,
    ) {
        (Some(_), Some(Ok(true)), _) => ("may read".into(), Role::Ok),
        (Some(_), Some(Ok(false)), _) => ("403 services/proxy".into(), Role::Bad),
        (Some(_), Some(Err(why)), _) => (why.clone(), Role::Bad),
        (None, _, Some(Ok(found))) => (format!("{} found", found.len()), Role::Muted),
        (None, _, Some(Err(why))) => (why.clone(), Role::Bad),
        _ => ("not looked yet".into(), Role::Ghost),
    }
}
