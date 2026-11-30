//! The clusters the agent attaches to its own session, or lets go of.

use groove_types::Attached;

use super::Write;
use crate::{AppState, Services, Spawner};

/// A context Groove knows, its whole cluster.
pub(super) fn attach(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    write: Write,
) {
    let Some(attached) = asked(&write) else {
        return write.reply.failed("attach_cluster needs a context");
    };
    if let Err(e) = state.config.known_cluster(&attached.context) {
        return write.reply.failed(e.message);
    }
    if state.session.get(&write.session).is_none() {
        return write.reply.failed(crate::tools::NO_SESSION);
    }
    let said = format!("attached {}", named(&attached));
    crate::session::attach_cluster(state, services, spawner, &write.session, attached);
    write.reply.said(said);
}

/// A context the session holds let go of, whatever of it the session holds.
pub(super) fn detach(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    write: Write,
) {
    let Some(asked) = asked(&write) else {
        return write.reply.failed("detach_cluster needs a context");
    };
    let Some(open) = state.session.get(&write.session) else {
        return write.reply.failed(crate::tools::NO_SESSION);
    };
    let held: Vec<Attached> = open
        .clusters
        .iter()
        .filter(|one| one.context == asked.context)
        .cloned()
        .collect();
    if held.is_empty() {
        let all: Vec<String> = open.clusters.iter().map(named).collect();
        let why = format!(
            "the session does not hold {}; it holds: {}",
            asked.context,
            all.join(", ")
        );
        return write.reply.failed(why);
    }
    for one in held {
        crate::session::detach_cluster(state, services, spawner, &write.session, one);
    }
    write.reply.said(format!("let go of {}", asked.context));
}

fn asked(write: &Write) -> Option<Attached> {
    Some(Attached {
        context: write.text("context")?.to_string(),
        namespace: None,
    })
}

/// `prod/api`, or `prod` for the whole cluster.
fn named(one: &Attached) -> String {
    match &one.namespace {
        Some(namespace) => format!("{}/{namespace}", one.context),
        None => one.context.clone(),
    }
}
