//! The `plan` controller: a session's steps, changed by the user or by its agent, kept with it.

use groove_types::{Author, Error, Op, SessionId, Timestamp};

use crate::{AppState, Continuation, Services, Spawner};

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `plan.change`: the user's change to a session's steps.
    Change { session: SessionId, ops: Vec<Op> },
    /// `plan.undo`: the steps as they stood before RESUME's last change.
    Undo { session: SessionId },
}

impl Command {
    pub fn id(&self) -> &'static str {
        match self {
            Command::Change { .. } => "plan.change",
            Command::Undo { .. } => "plan.undo",
        }
    }
}

pub fn dispatch(
    command: Command,
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
) {
    let session = match &command {
        Command::Change { session, .. } | Command::Undo { session } => session.clone(),
    };
    let Some(open) = state.session.get_mut(&session) else {
        return state.failed(Error::not_found(format!("no open session {session}")));
    };
    let changed = match command {
        Command::Change { ops, .. } => open.plan.apply(&ops, Author::You, Timestamp::now()),
        Command::Undo { .. } => {
            open.plan.undo(Timestamp::now());
            Ok(())
        }
    };
    match changed {
        Ok(()) => kept(state, services, spawner, &session, |_| {}),
        Err(why) => state.failed(Error::invalid(why)),
    }
}

/// The session's plan written to the store as it stands; `then` runs with what the write said.
pub(crate) fn kept(
    state: &AppState,
    services: &Services,
    spawner: &dyn Spawner,
    session: &SessionId,
    then: impl FnOnce(Result<(), String>) + Send + 'static,
) {
    let Some(plan) = state.session.get(session).map(|open| open.plan.clone()) else {
        return then(Err(crate::tools::NO_SESSION.to_string()));
    };
    let (service, session) = (services.session.clone(), session.clone());
    spawner.spawn(Box::pin(async move {
        let written = service.write_plan(&session, &plan).await;
        let said = written.as_ref().map_err(|e| e.message.clone()).map(drop);
        then(said);
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            if let Err(e) = written {
                state.failed(e);
            }
        }) as Continuation
    }));
}
