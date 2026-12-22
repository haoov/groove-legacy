//! A terminal that drew: a line waiting typed at its prompt, a sent command's output to the
//! agent, its cluster named again when its `KUBECONFIG` moved.

use groove_types::{SessionId, ShellRun, fenced};

use crate::{AppState, Continuation, Services, Spawner};

/// What the terminal `id` told since it last drew.
pub(crate) fn damaged(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, id): (&SessionId, u64),
) {
    state.shell.flush(session, id);
    let terminal = state.shell.terminal(session, id);
    let sent = terminal.map(|one| one.take_sent()).unwrap_or_default();
    for run in sent {
        let text = fenced(&[shown(run)], "");
        let say = crate::agent::Command::Say {
            session: session.clone(),
            text: text.trim_end().to_string(),
        };
        crate::dispatch(crate::Command::Agent(say), state, services, spawner);
    }
    named(state, spawner, (session, id));
}

/// A sent command as the conversation's chip reads it.
fn shown(run: groove_shell_service::Run) -> ShellRun {
    ShellRun {
        line: run.line,
        exit: run.exit,
        lines: run.lines,
        output: run.output.to_string(),
    }
}

/// The cluster the terminal's `KUBECONFIG` makes current, read again once it moved or a command ended.
fn named(state: &mut AppState, spawner: &dyn Spawner, (session, id): (&SessionId, u64)) {
    let Some(kubeconfig) = state.shell.unnamed(session, id) else {
        return;
    };
    let was = state
        .shell
        .shell(session)
        .and_then(|one| one.context.clone());
    state.shell.named(session, id, (kubeconfig.clone(), was));
    let set = (!kubeconfig.0.is_empty()).then(|| std::ffi::OsString::from(&kubeconfig.0));
    let paths = groove_cluster_service::paths(set.as_deref(), &state.env.home);
    let session = session.clone();
    spawner.spawn(Box::pin(async move {
        let current = groove_cluster_service::current(paths).await;
        let context = current.map(|(context, namespace)| format!("{context}/{namespace}"));
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            state.shell.named(&session, id, (kubeconfig, context));
        }) as Continuation
    }));
}
