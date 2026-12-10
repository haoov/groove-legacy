//! Groove's own bash of a session, which the prompt's `$` commands run in.

use groove_shell_service::{PtySpec, Rc, Reported, bash, full_screen, prompt, spec};
use groove_types::{Error, ErrorKind, SessionId};

use super::Made;
use crate::{AppState, Continuation, Services, Spawner};

/// Its grid until the section shows it.
const SIZE: (u16, u16) = (120, 32);

/// The session's bash started, unless one runs; one that ended is taken away first.
pub(super) fn bind(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    session: SessionId,
) {
    if state.shell.live(&session) {
        return;
    }
    if let Some(dead) = state.shell.bound(&session).map(|one| one.id) {
        super::close(state, &session, dead);
    }
    let id = state.shell.bind(&session);
    let dir = state.env.data_dir.join("shell");
    let own = state.env.config_dir.join("shell.bash");
    let config = state.config.config.as_ref();
    let bashrc = config.is_none_or(|one| one.shell.bashrc);
    let home = state.env.home.clone();
    let made: Made = Box::new(move |cwd| {
        Box::pin(async move {
            let rc = Rc { bashrc, own: &own };
            let (program, args) = bash(&dir, rc)
                .await
                .map_err(|e| Error::new(ErrorKind::Io, e.to_string()))?;
            let made = spec("", (cwd, &home), SIZE);
            Ok(PtySpec {
                program,
                args,
                ..made
            })
        })
    });
    super::start::start(state, services, spawner, (session, id), made);
}

/// A line run in the session's bash, started first when it has none; a full-screen program refused.
pub(super) fn run(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, line): (SessionId, String),
) {
    if let Some(program) = full_screen(&line) {
        let said = format!("{program} takes the whole screen: run it in a terminal tab");
        return state.failed(Error::new(ErrorKind::Invalid, said));
    }
    bind(state, services, spawner, session.clone());
    state.shell.run(&session, &line);
}

/// The prompt line made again once the bash reports another folder or kubeconfig.
pub(super) fn refresh(state: &mut AppState, spawner: &dyn Spawner, session: &SessionId) {
    let Some((cwd, kubeconfig)) = state.shell.moved(session) else {
        return;
    };
    let (user, home) = (state.env.user.clone(), state.env.home.clone());
    let session = session.clone();
    spawner.spawn(Box::pin(async move {
        let reported = Reported {
            user: &user,
            home: &home,
            cwd: cwd.as_deref(),
            kubeconfig: kubeconfig.as_deref(),
        };
        let line = prompt(reported).await;
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            state.shell.lined(&session, line)
        }) as Continuation
    }));
}
