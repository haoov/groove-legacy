//! A task bound to an explorer in place: same id, same conversation, the agent kept running.

use groove_task_service::Fetched;
use groove_types::{SessionId, StatusIntent, TaskKey};

use crate::asker::Asker;
use crate::{AppState, Continuation, Services, Spawner};

pub(crate) const NOT_EXPLORER: &str = "a task is bound only to a session that has none";

/// The task read at its source, then bound to this explorer.
pub fn bind(
    state: &mut AppState,
    spawner: &dyn Spawner,
    session: &SessionId,
    key: TaskKey,
    asker: Asker,
) {
    let free = state
        .session
        .get(session)
        .is_some_and(|open| open.session.task.is_none());
    if !free {
        return asker.refused(state, NOT_EXPLORER);
    }
    let sources = state.task.sources(state.config.config.as_ref());
    let job = state.begin(format!("reading {}", key.external_id()));
    let session = session.clone();
    spawner.spawn(Box::pin(async move {
        let read = groove_task_service::fetch(&sources, &key).await;
        Box::new(
            move |state: &mut AppState, services: &Services, spawner: &dyn Spawner| {
                state.end(job);
                match read {
                    Ok(read) => bound(state, services, spawner, (session, read), asker),
                    Err(e) => asker.failed(state, e),
                }
            },
        ) as Continuation
    }));
}

/// The rows and the explorer branches handed to the task, unless another session works it.
fn bound(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (id, read): (SessionId, Fetched),
    asker: Asker,
) {
    if let Some(other) = super::working(state, &read.task).filter(|one| *one != id) {
        let said = format!("{other} already works {}", read.task.short_id);
        return asker.refused(state, said);
    }
    let Some(open) = state.session.get(&id) else {
        return;
    };
    let (session, worktrees) = (open.session.clone(), open.worktrees.clone());
    let (service, task) = (services.session.clone(), read.task.clone());
    let job = state.begin(format!("binding {} to {id}", task.short_id));
    spawner.spawn(Box::pin(async move {
        let done = service.bind(&session, &worktrees, &task).await;
        Box::new(
            move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
                state.end(job);
                match done {
                    Ok((session, worktrees)) => {
                        let said = format!(
                            "this session now works {}: {}",
                            read.task.short_id, read.task.title
                        );
                        state.session.bound(session, worktrees);
                        let external_id = read.task.external_id.clone();
                        state.task.synced(read);
                        super::status::set(state, spawner, &external_id, StatusIntent::InProgress);
                        crate::workspace::follow(state, spawner);
                        asker.done(|| said);
                    }
                    Err(e) => asker.failed(state, e),
                }
            },
        ) as Continuation
    }));
}
