//! The session's resume: asked of its agent, written by it, waited on until it lands or the agent stops.

use groove_types::{AgentStatus, Error, Resume, SessionId};

use crate::AppState;

/// The skill the agent is sent, as the user would type it.
pub const RESUME: &str = "/groove:resume";

/// The resume skill said to the session's agent, queued behind its turn; the resume waited on.
pub fn ask(state: &mut AppState, session: &SessionId) {
    if state.agent.stream(session).is_none() {
        let why = format!("the agent of {session} is not running");
        return state.failed(Error::invalid(why));
    }
    let Some(open) = state.session.get_mut(session) else {
        return state.failed(Error::not_found(format!("no open session {session}")));
    };
    open.resuming = true;
    crate::agent::say(state, session, RESUME);
}

/// The resume the agent wrote, on the open session in place of the last; whether it is open.
pub(crate) fn written(state: &mut AppState, session: &SessionId, resume: Resume) -> bool {
    let Some(open) = state.session.get_mut(session) else {
        return false;
    };
    open.resumed(resume);
    true
}

/// The resume no longer waited on.
pub(crate) fn dropped(state: &mut AppState, session: &SessionId) {
    if let Some(open) = state.session.get_mut(session) {
        open.resuming = false;
    }
}

/// Every resume waited on from an agent that is gone, ended or failed, no longer waited on.
pub(crate) fn unanswered(state: &mut AppState) {
    let gone = |status: Option<AgentStatus>| {
        matches!(
            status,
            None | Some(AgentStatus::Exited { .. } | AgentStatus::Error { .. })
        )
    };
    let waiting = state.session.open.iter().filter(|one| one.resuming);
    let ended: Vec<SessionId> = waiting
        .map(|one| one.session.id.clone())
        .filter(|id| gone(state.agent.status(id)))
        .collect();
    ended.iter().for_each(|id| dropped(state, id));
}
