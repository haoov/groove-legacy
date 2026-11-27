//! The tasks' start dates, filled from the sessions on disk.

use groove_types::{Day, ExternalId};

use crate::AppState;

/// Each task's Start the source left out, from the day its first session opened.
pub(crate) fn fill(state: &mut AppState) {
    let started = started(state);
    state.task.started(started);
}

/// The day each task's sessions opened.
fn started(state: &AppState) -> Vec<(ExternalId, Day)> {
    let living = state.session.living.iter();
    living
        .filter_map(|one| {
            Some((
                one.session.kind.task()?.clone(),
                one.session.created_at.day(),
            ))
        })
        .collect()
}
