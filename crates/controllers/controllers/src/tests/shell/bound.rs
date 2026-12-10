//! Groove's own bash: the prompt's commands run in it, and it reports the prompt line.

use crate::session::Command as SessionCommand;
use crate::shell::Command;
use crate::tests::fixture::until;
use crate::{AppState, Command as Cmd, dispatch};

#[test]
fn a_line_run_starts_groove_s_bash_apart_from_the_tabs_and_reads_the_user_s_file() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    std::fs::create_dir_all(home.path().join("config")).unwrap();
    let own = home.path().join("config/shell.bash");
    std::fs::write(own, "export GROOVE_OWN=sourced\n").unwrap();
    let explorer = SessionCommand::OpenExplorer { title: None };
    dispatch(Cmd::Session(explorer), &mut state, &services, &spawner);
    let session = state.session.selected.clone().unwrap();
    let open = Command::Open {
        session: session.clone(),
        cols: 80,
        rows: 24,
    };
    dispatch(Cmd::Shell(open), &mut state, &services, &spawner);
    let shown = state.shell.shells(&session).unwrap().selected;
    let run = |line: &str| {
        Cmd::Shell(Command::Run {
            session: session.clone(),
            line: line.into(),
        })
    };
    dispatch(
        run("echo $GROOVE_OWN $GIT_PAGER"),
        &mut state,
        &services,
        &spawner,
    );
    dispatch(run("cd /"), &mut state, &services, &spawner);
    let ran = |s: &AppState| {
        let id = s.shell.bound(&session).map(|one| one.id);
        let terminal = id.and_then(|id| s.shell.terminal(&session, id));
        terminal.map(|one| one.runs()).unwrap_or_default()
    };
    until(&spawner, &services, &mut state, |s| {
        ran(s).iter().filter(|one| one.exit.is_some()).count() == 2
    });
    assert_eq!(ran(&state)[0].output.trim(), "sourced cat");
    let shells = state.shell.shells(&session).unwrap();
    assert_eq!((shells.selected, shells.tabs.len()), (shown, 1));
    until(&spawner, &services, &mut state, |s| {
        let line = s.shell.bound(&session).and_then(|one| one.line.as_ref());
        line.is_some_and(|one| one.dir == "/")
    });
    let line = state.shell.bound(&session).unwrap().line.clone().unwrap();
    assert_eq!(line.user, "me");
}

#[test]
fn a_full_screen_program_is_refused_before_the_bash_starts() {
    let (_home, spawner, services, mut state) = crate::tests::fixture::fresh();
    let explorer = SessionCommand::OpenExplorer { title: None };
    dispatch(Cmd::Session(explorer), &mut state, &services, &spawner);
    let session = state.session.selected.clone().unwrap();
    let run = Command::Run {
        session: session.clone(),
        line: "git log | less".into(),
    };
    dispatch(Cmd::Shell(run), &mut state, &services, &spawner);
    assert!(state.shell.bound(&session).is_none());
    let said = state.errors.last().map(|one| one.what.message.clone());
    assert!(said.is_some_and(|one| one.starts_with("less takes the whole screen")));
}
