//! A line typed after `>>` in a terminal: run there, its output sent to the agent once it ends.

use crate::shell::Command;
use crate::tests::fixture::{self, until};
use crate::{Command as Cmd, dispatch};

#[test]
fn a_line_after_two_chevrons_sends_its_output_once_and_a_plain_one_sends_nothing() {
    let (home, spawner, services, mut state) = fixture::fresh();
    let session = fixture::explorer(&mut state, &services, &spawner);
    let typed = |text: &str| Command::Type {
        session: session.clone(),
        text: text.into(),
        cols: 80,
        rows: 24,
    };
    dispatch(
        Cmd::Shell(typed("echo plain\r")),
        &mut state,
        &services,
        &spawner,
    );
    let id = state.shell.shell(&session).expect("a terminal opens").id;
    let shows = |text: &'static str| {
        let session = session.clone();
        move |s: &crate::AppState| {
            let Some(terminal) = s.shell.terminal(&session, id) else {
                return false;
            };
            let screen = terminal.screen();
            (0..screen.rows).any(|at| screen.line(at) == text)
        }
    };
    until(&spawner, &services, &mut state, shows("plain"));
    dispatch(
        Cmd::Shell(typed(">> echo $((6*7))\r")),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, shows("42"));
    let words = |home: &std::path::Path| {
        let heard = fixture::heard(home, session.as_str());
        heard.map(|(_, words)| words).unwrap_or_default()
    };
    until(&spawner, &services, &mut state, |_| {
        !words(home.path()).is_empty()
    });
    for _ in 0..3 {
        spawner.drain(&mut state, &services);
    }
    let words = words(home.path());
    assert_eq!(words.len(), 1, "sent once, the plain line not: {words:?}");
    let said = &words[0];
    assert!(said.starts_with("````shell exit=0 lines=1"), "{said}");
    assert!(
        said.contains("$ echo $((6*7))") && said.contains("42"),
        "{said}"
    );
}
