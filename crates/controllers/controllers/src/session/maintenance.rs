//! A maintenance task: marked by the user, each of its firing alerts investigated in a session.

use groove_session_service::ClusterWrite;
use groove_types::{Alert, AlertSession, Attached, NewChart, SessionId, Timestamp};

use super::Command;
use super::open::{Start, begun_with};
use crate::spawn::record;
use crate::{AppState, Services, Spawner};

/// What an alert's session starts from: the alert, its brief, its cluster and its chart.
pub(crate) struct Investigated {
    pub alert: Alert,
    pub brief: String,
    pub attached: Option<Attached>,
    pub chart: Option<NewChart>,
}

/// The maintenance flag, then the clusters.
pub(super) fn dispatch(
    command: Command,
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
) {
    match command {
        Command::SetMaintenance { session, on } => {
            set_maintenance(state, services, spawner, &session, on)
        }
        other => super::clusters::dispatch(other, state, services, spawner),
    }
}

/// The task marked as maintenance or no longer; any other kind is refused.
pub fn set_maintenance(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    id: &SessionId,
    on: bool,
) {
    let Some(open) = state.session.get_mut(id) else {
        return;
    };
    if open.session.task.is_none() {
        return state.failed(groove_types::Error::invalid(
            "only a task is marked as maintenance",
        ));
    }
    open.state.maintenance = on;
    crate::alert::poll(state, services, spawner, Timestamp::now());
    let (service, id) = (services.session.clone(), id.clone());
    record(
        spawner,
        async move { service.set_maintenance(&id, on).await },
    );
}

/// A session of its own for an alert `from` lists: selected, its agent started on
/// `groove:investigate` with the brief, the alert's cluster held and its chart drawn.
pub(crate) fn investigated(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    from: &SessionId,
    asked: Investigated,
) {
    let now = Timestamp::now();
    let session = groove_session_service::explorer(Some(&asked.alert.title), now);
    let start = Start {
        prompt: Some(format!("/groove:investigate {}", asked.brief)),
        beside: false,
    };
    begun_with(state, spawner, session.clone(), now, start);
    let link = AlertSession {
        session: session.id.clone(),
        from: from.clone(),
        dedup_key: asked.alert.dedup_key.clone(),
        title: asked.alert.title.clone(),
        priority: asked.alert.priority.clone(),
        cluster: asked.alert.cluster.clone(),
        namespace: asked.alert.namespace.clone(),
    };
    let writes = held(state, &session.id, asked.attached);
    if let Some(open) = state.session.get_mut(from) {
        open.alerted.push(link.clone());
    }
    let made = Made {
        session,
        link,
        writes,
        chart: asked.chart,
    };
    created(services, spawner, made, now);
}

/// What an alert's session holds on disk.
struct Made {
    session: groove_types::Session,
    link: AlertSession,
    writes: Vec<ClusterWrite>,
    chart: Option<NewChart>,
}

/// The session written down with its alert, its clusters and its first chart; the rail listed again.
fn created(services: &Services, spawner: &dyn Spawner, made: Made, now: Timestamp) {
    let service = services.session.clone();
    spawner.spawn(Box::pin(async move {
        let Made {
            session,
            link,
            writes,
            chart,
        } = made;
        let written = async {
            service.create_for_alert(&session, &link, now).await?;
            service.hold_clusters(&session.id, writes);
            service.flush_clusters().await?;
            match chart {
                Some(new) => service
                    .add_chart(&session.id, &new, groove_types::Place::default_at())
                    .await
                    .map(Some),
                None => Ok(None),
            }
        };
        let written = written.await;
        Box::new(
            move |state: &mut AppState, services: &Services, spawner: &dyn Spawner| {
                match written {
                    Ok(chart) => {
                        let open = state.session.get_mut(&session.id);
                        open.into_iter()
                            .for_each(|one| one.charts.extend(chart.clone()));
                    }
                    Err(e) => state.failed(e),
                }
                super::rail::list(services, spawner);
            },
        ) as crate::Continuation
    }));
}

/// The alert's cluster held by its session; the write that holds it on disk.
fn held(state: &mut AppState, id: &SessionId, attached: Option<Attached>) -> Vec<ClusterWrite> {
    let (Some(open), Some(attached)) = (state.session.get_mut(id), attached) else {
        return Vec::new();
    };
    open.attach(attached.clone());
    vec![ClusterWrite::Attach(attached, Timestamp::now())]
}
