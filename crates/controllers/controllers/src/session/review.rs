//! Reviewing someone else's MR: the session, its repo, and its branch checked out.

use groove_session_service::review_session;
use groove_types::{ReviewMr, SessionId, Timestamp, WorktreeSpec};

use crate::asker::Asker;
use crate::session::Start;
use crate::{AppState, Services, Spawner, session};

/// What a review's agent is first sent to review the MR beside the user.
pub const CO_REVIEW: &str = "/groove:co-review";

/// The session that reviews this MR: the one it has, or a new one on the MR's branch.
pub fn open_review(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    at: &ReviewMr,
) {
    open_review_with(state, services, spawner, at, Start::default());
}

/// The same, a new session started as `start` says; one beside leaves an existing one unselected.
pub(crate) fn open_review_with(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    at: &ReviewMr,
    start: Start,
) {
    let id = SessionId::new(at.session_id());
    if state.session.get(&id).is_some() {
        if start.beside {
            return;
        }
        return session::select(state, services, spawner, &id);
    }
    if at.clone_url().is_none() {
        return state.failed(groove_session_service::unsourced(at));
    }
    let now = Timestamp::now();
    let session = review_session(at, now);
    let auto = session::begun_with(state, spawner, session.clone(), now, start);
    let spec = WorktreeSpec {
        branch: Some(at.source_branch.clone()),
        target: Some(at.target_branch.clone()),
        track_remote: Some(at.source_branch.clone()),
        mr_head: Some(at.head_ref()),
    };
    let (service, pending) = (
        services.session.clone(),
        state.begin(format!("checking out {}", at.project)),
    );
    let at = at.clone();
    session::added(spawner, (pending, None), Asker::Ui, async move {
        let added = service.open_review(&session, &at, &spec, now).await?;
        service.set_auto_approve(&session.id, auto).await?;
        Ok(added)
    });
}
