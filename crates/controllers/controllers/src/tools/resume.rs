//! The resume the agent writes on its session's Overview, with no human deciding first.

use groove_agent_service::Call;
use groove_types::{Resume, Timestamp};

use crate::{AppState, Continuation, Services, Spawner};

/// The resume on the session at once, then stored; the agent answered once it is.
pub(super) fn write(state: &mut AppState, services: &Services, spawner: &dyn Spawner, call: Call) {
    let session = super::session(&call);
    let Some(summary) = call
        .text("summary")
        .map(str::trim)
        .filter(|one| !one.is_empty())
    else {
        return call.reply.failed("write_resume needs a summary");
    };
    let items = |name| Resume::items(call.texts(name).unwrap_or_default());
    let turns = state.agent.chat(&session).map(|chat| chat.turns());
    let resume = Resume {
        summary: summary.to_string(),
        done: items("done"),
        needs_you: items("needs_you"),
        next: items("next"),
        written_at: Timestamp::now(),
        turns: turns.and_then(|one| u32::try_from(one).ok()),
    };
    if !crate::session::resume_written(state, &session, resume.clone()) {
        return call.reply.failed(super::NO_SESSION);
    }
    let service = services.session.clone();
    spawner.spawn(Box::pin(async move {
        match service.write_resume(&session, &resume).await {
            Ok(()) => call
                .reply
                .said("wrote the resume on the session's Overview"),
            Err(e) => call.reply.failed(e.message.clone()),
        }
        Box::new(|_: &mut AppState, _: &Services, _: &dyn Spawner| {}) as Continuation
    }));
}
