//! One pipeline job's log, read from the forge for the MR tab, its caret moved and its text copied.

use groove_delivery_service::JobLog;
use groove_types::Edit;

use super::Whose;
use crate::{AppState, Continuation, Services, Spawner};

/// The job's log read from the selected worktree's forge, in place of the one shown.
pub(super) fn read(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (id, name): (String, String),
) {
    let Some(whose) = Whose::selected(state) else {
        return;
    };
    state.delivery.job = Some(JobLog::asked(id.clone(), name.clone()));
    let (service, job) = (
        services.delivery.clone(),
        state.begin(format!("reading {name}")),
    );
    spawner.spawn(Box::pin(async move {
        let read = service.job_log(&whose.repo, &id).await;
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            state.end(job);
            let Some(shown) = state.delivery.job.as_mut().filter(|one| one.id == id) else {
                return;
            };
            match read {
                Ok(text) => shown.read(&text),
                Err(e) => shown.failed = Some(e.to_string()),
            }
        }) as Continuation
    }));
}

/// A caret move in the log; it never changes.
pub(super) fn caret(state: &mut AppState, edit: &Edit) {
    let buffer = state
        .delivery
        .job
        .as_mut()
        .and_then(|one| one.buffer.as_mut());
    if let Some(buffer) = buffer.filter(|_| edit.moves()) {
        buffer.edit(edit);
    }
}

/// What the caret holds in the log, to the clipboard.
pub(super) fn copy(state: &AppState, services: &Services, spawner: &dyn Spawner) {
    let held = state
        .delivery
        .job
        .as_ref()
        .and_then(|one| one.buffer.as_ref());
    let said = held.map(|one| one.selected()).unwrap_or_default();
    crate::workspace::copied(services, spawner, said);
}
