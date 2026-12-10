//! The agent's conversation: its transcript is followed, and the user speaks to it.

use std::path::PathBuf;

use groove_agent_service::Event as AgentEvent;
use groove_types::{SessionId, Timestamp};

use crate::{AppState, Event, Services, Spawner, apply};

/// The transcript the session's agent writes to, followed before it exists.
pub(super) fn follow_own(state: &mut AppState, spawner: &dyn Spawner, session: SessionId) {
    let cwd = state.config.worktree_root(&state.env.home);
    let path = groove_agent_service::transcript_file(&state.env.home, &cwd, session.as_str());
    follow(state, spawner, session, path);
}

pub(super) fn follow(
    state: &mut AppState,
    spawner: &dyn Spawner,
    session: SessionId,
    path: PathBuf,
) {
    if state.agent.transcript(&session) == Some(path.as_path()) {
        return;
    }
    let heeded = state.agent.follow(&session, path.clone());
    let (sink, read) = (spawner.sink(), path.clone());
    let send = move |heard| {
        let (session, transcript) = (session.clone(), read.clone());
        sink.deliver(Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
                let event = AgentEvent::Heard {
                    session,
                    transcript,
                    heard,
                };
                apply(Event::Agent(event), state)
            },
        ));
    };
    spawner.detach(Box::pin(groove_agent_service::follower(path, heeded, send)));
}

/// Words typed in Groove's own prompt, sent to the agent, started if it sleeps, and shown waiting.
pub(crate) fn say(state: &mut AppState, spawner: &dyn Spawner, session: &SessionId, text: &str) {
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    super::tell(state, spawner, session, text);
    let said = AgentEvent::Said {
        session: session.clone(),
        text: text.to_string(),
    };
    apply(Event::Agent(said), state);
}

/// The agent switched to `model`, kept as the one it answers with, and the one its next launch takes.
pub(super) fn model(state: &mut AppState, session: &SessionId, model: String) {
    let set = state.agent.stream(session).map(|one| one.set_model(&model));
    if set.is_none_or(|set| set.is_ok()) {
        state.agent.chose(session, model);
    }
}

/// The turn stopped where it stands.
pub(super) fn interrupt(state: &mut AppState, session: &SessionId) {
    crate::session::resume_dropped(state, session);
    if let Some(stream) = state.agent.stream(session) {
        let _ = stream.interrupt();
    }
}

/// The ask `id` answered: the tool runs on the picked answers, or the agent hears it may not.
pub(super) fn answer(
    state: &mut AppState,
    session: &SessionId,
    id: &str,
    (allow, picked): (bool, &[String]),
) {
    let Some(asked) = state.agent.answered(session, id, Timestamp::now()) else {
        return;
    };
    let Some(stream) = state.agent.stream(session) else {
        return;
    };
    let _ = match allow {
        true => stream.allow(id, asked.answered(picked)),
        false => stream.deny(id, REFUSED),
    };
}

/// What a headless agent hears when the user refuses a tool.
const REFUSED: &str =
    "The user refused this tool call. Do not run it again; ask what to do instead.";
