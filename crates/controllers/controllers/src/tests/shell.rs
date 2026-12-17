//! The drawer's terminal: where it opens, what replaces it, and that it goes with its session.

mod pods;
mod sent;

use crate::session::Command as SessionCommand;
use crate::shell::Command;
use crate::tests::fixture::until;
use crate::{AppState, Command as Cmd, Services, SyncSpawner, dispatch};

/// An explorer open, and a terminal opened in it.
fn opened() -> (
    tempfile::TempDir,
    SyncSpawner,
    Services,
    AppState,
    groove_types::SessionId,
    u64,
) {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    let explorer = SessionCommand::OpenExplorer { title: None };
    dispatch(Cmd::Session(explorer), &mut state, &services, &spawner);
    let session = state.session.selected.clone().unwrap();
    let open = Command::Open {
        session: session.clone(),
        cols: 80,
        rows: 24,
    };
    dispatch(Cmd::Shell(open), &mut state, &services, &spawner);
    let id = state.shell.shell(&session).map(|one| one.id).unwrap();
    let ready = session.clone();
    until(&spawner, &services, &mut state, |s| {
        s.shell.terminal(&ready, id).is_some()
    });
    (home, spawner, services, state, session, id)
}

#[test]
fn a_terminal_opens_in_the_session_s_own_directory() {
    let (home, spawner, services, mut state, session, id) = opened();
    let send = Command::Send {
        session: session.clone(),
        id,
        bytes: b"pwd; exit\n".to_vec(),
    };
    dispatch(Cmd::Shell(send), &mut state, &services, &spawner);
    let gone = session.clone();
    until(&spawner, &services, &mut state, |s| {
        let shell = s.shell.shell(&gone).filter(|one| one.id == id);
        shell.is_some_and(|one| one.exited.is_some())
    });
    let screen = state.shell.terminal(&session, id).unwrap().screen();
    let dir = home.path().join("code/worktrees").join(session.as_str());
    // A long path wraps, so the rows are read as one run of text.
    let said: String = (0..screen.rows).map(|at| screen.line(at)).collect();
    assert!(said.contains(dir.to_string_lossy().as_ref()), "{said:?}");
}

#[test]
fn closing_the_session_ends_its_terminal() {
    let (_home, spawner, services, mut state, session, _) = opened();
    let close = SessionCommand::Close {
        session: session.clone(),
    };
    dispatch(Cmd::Session(close), &mut state, &services, &spawner);
    assert!(state.shell.shell(&session).is_none());
}

#[test]
fn opening_keeps_a_live_terminal_and_replaces_one_that_exited() {
    let (_home, spawner, services, mut state, session, id) = opened();
    let open = || {
        Cmd::Shell(Command::Open {
            session: session.clone(),
            cols: 80,
            rows: 24,
        })
    };
    dispatch(open(), &mut state, &services, &spawner);
    assert_eq!(state.shell.shell(&session).map(|one| one.id), Some(id));
    let exit = Command::Send {
        session: session.clone(),
        id,
        bytes: b"exit\n".to_vec(),
    };
    dispatch(Cmd::Shell(exit), &mut state, &services, &spawner);
    let gone = session.clone();
    until(&spawner, &services, &mut state, |s| !s.shell.live(&gone));
    dispatch(open(), &mut state, &services, &spawner);
    let now = state.shell.shell(&session).map(|one| one.id);
    assert!(now.is_some_and(|one| one != id), "a new terminal");
}

#[test]
fn a_word_selected_on_a_terminal_copies_to_the_clipboard() {
    let (_home, spawner, services, mut state, session, id) = opened();
    let send = Command::Send {
        session: session.clone(),
        id,
        bytes: b"printf 'gro''ovy\\n'\n".to_vec(),
    };
    dispatch(Cmd::Shell(send), &mut state, &services, &spawner);
    let shown = |s: &AppState| {
        let screen = s.shell.terminal(&session, id)?.screen();
        (0..screen.rows).find_map(|at| {
            let line = screen.line(at);
            let output = line.trim_end().ends_with("groovy") && !line.contains("printf");
            line.find("groovy").filter(|_| output).map(|col| (col, at))
        })
    };
    until(&spawner, &services, &mut state, |s| shown(s).is_some());
    let (col, row) = shown(&state).unwrap();
    let select = Command::Select {
        session: session.clone(),
        id,
        col: col + 2,
        row,
        kind: crate::shell_service::Select::Word,
        from: true,
    };
    dispatch(Cmd::Shell(select), &mut state, &services, &spawner);
    let copy = Command::Copy {
        session: session.clone(),
        id,
    };
    dispatch(Cmd::Shell(copy), &mut state, &services, &spawner);
    spawner.drain(&mut state, &services);
    let copied = spawner.block_on(services.clipboard.read());
    assert_eq!(copied.as_deref(), Some("groovy"));
}
