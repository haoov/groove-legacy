//! A terminal's place reserved, and what it runs spawned in a job with its hooks.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use groove_shell_service::{Event as ShellEvent, Hooks, PtySpec, spawn};
use groove_types::SessionId;

use crate::spawn::coalesced;
use crate::{AppState, Continuation, Event, Services, Spawner, apply};

/// What a terminal runs, once the session's directory is known.
pub(super) type Made =
    Box<dyn FnOnce(PathBuf) -> Pin<Box<dyn Future<Output = Spec> + Send>> + Send>;

type Spec = Result<PtySpec, groove_types::Error>;

/// A new terminal's place at once, alone or `beside` the tab's; what it runs spawned in a job.
pub(super) fn open(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, beside): (SessionId, bool),
    made: Made,
) -> u64 {
    let id = state.shell.reserve(&session, beside);
    start(state, services, spawner, (session, id), made);
    id
}

/// What runs in the place `id`, spawned in a job.
pub(super) fn start(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, id): (SessionId, u64),
    made: Made,
) {
    let palette = groove_shell_service::palette(state.config.theme());
    let (sink, service) = (spawner.sink(), services.session.clone());
    spawner.spawn(Box::pin(async move {
        let hooks = hooks(&sink, &session, id);
        let result = match service.session_dir(&session).await {
            Ok(cwd) => match made(cwd).await {
                Ok(spec) => Ok(spawn(spec, palette, hooks).await),
                Err(e) => Ok(Err(e)),
            },
            Err(e) => Err(e),
        };
        Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| match result {
                Ok(result) => state.shell.started(&session, id, result),
                Err(e) => {
                    state.shell.close(&session, id);
                    state.failed(e);
                }
            },
        ) as Continuation
    }));
}

fn hooks(sink: &std::sync::Arc<dyn crate::Deliver>, session: &SessionId, id: u64) -> Hooks {
    let damaged = session.clone();
    let on_damage = Box::new(coalesced(sink.clone(), move || {
        let session = damaged.clone();
        Box::new(
            move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
                apply(
                    Event::Shell(ShellEvent::Damaged {
                        session: session.clone(),
                        id,
                    }),
                    state,
                );
                super::bound::refresh(state, spawner, &session);
            },
        )
    }));
    let (sink, session) = (sink.clone(), session.clone());
    let on_exit = Box::new(move |code| {
        sink.deliver(Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
                apply(
                    Event::Shell(ShellEvent::Exited { session, id, code }),
                    state,
                )
            },
        ));
    });
    Hooks { on_damage, on_exit }
}
