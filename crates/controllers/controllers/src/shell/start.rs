//! A terminal's place reserved, and what it runs spawned in a job with its hooks.

use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use groove_shell_service::{Event as ShellEvent, Hooks, PtySpec, Rc, bash, spawn, spec};
use groove_types::{Error, ErrorKind, SessionId};

use crate::spawn::coalesced;
use crate::{AppState, Continuation, Event, Services, Spawner, apply};

/// What a terminal runs, once the session's directory is known.
pub(super) type Made =
    Box<dyn FnOnce(PathBuf) -> Pin<Box<dyn Future<Output = Spec> + Send>> + Send>;

type Spec = Result<PtySpec, Error>;

/// Groove's bash: the user's bashrc, their file for Groove's shell, then the marks.
pub(super) fn groove_bash(state: &AppState, size: (u16, u16)) -> Made {
    let dir = state.env.data_dir.join("shell");
    let own = state.env.config_dir.join("shell.bash");
    let config = state.config.config.as_ref();
    let bashrc = config.is_none_or(|one| one.shell.bashrc);
    let home = state.env.home.clone();
    Box::new(move |cwd| {
        Box::pin(async move {
            let rc = Rc { bashrc, own: &own };
            let (program, args) = bash(&dir, rc)
                .await
                .map_err(|e| Error::new(ErrorKind::Io, e.to_string()))?;
            let made = spec("", (cwd, &home), size);
            Ok(PtySpec {
                program,
                args,
                ..made
            })
        })
    })
}

/// A new terminal's place at once, alone or `beside` the tab's; what it runs spawned in a job.
pub(super) fn open(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, beside): (SessionId, bool),
    made: Made,
) -> u64 {
    let id = state.shell.reserve(&session, beside);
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
    id
}

fn hooks(sink: &std::sync::Arc<dyn crate::Deliver>, session: &SessionId, id: u64) -> Hooks {
    let damaged = session.clone();
    let on_damage = Box::new(coalesced(sink.clone(), move || {
        let session = damaged.clone();
        Box::new(
            move |state: &mut AppState, services: &Services, spawner: &dyn Spawner| {
                let event = ShellEvent::Damaged {
                    session: session.clone(),
                    id,
                };
                apply(Event::Shell(event), state);
                super::damaged(state, services, spawner, (&session, id));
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
