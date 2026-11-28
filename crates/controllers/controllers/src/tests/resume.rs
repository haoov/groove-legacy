//! The session's resume: asked of its agent, written back by it through `write_resume`.

use groove_types::SessionId;
use serde_json::json;

use crate::tests::fixture::{self, until};
use crate::tests::tools::asked;
use crate::{AppState, Command, Services, SyncSpawner, agent, dispatch, session};

/// The explorer, in the store as well, its agent started on its stream.
fn started(state: &mut AppState, services: &Services, spawner: &SyncSpawner) -> SessionId {
    let open = state.session.open[0].session.clone();
    let store = services.session.store();
    spawner
        .block_on(store.create_explorer(&open))
        .expect("the explorer stored");
    let id = open.id;
    let start = agent::Command::Start {
        session: id.clone(),
    };
    dispatch(Command::Agent(start), state, services, spawner);
    until(spawner, services, state, |s| s.agent.stream(&id).is_some());
    id
}

fn resuming(state: &AppState, id: &SessionId) -> bool {
    state.session.get(id).expect("open").resuming
}

#[test]
fn resume_sends_the_skill_to_the_agent_and_waits_until_an_interrupt() {
    let (home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    assert!(resuming(&state, &id), "writing until the resume lands");
    let heard = || fixture::heard(home.path(), "explorer-1").map(|(_, said)| said);
    until(&spawner, &services, &mut state, |_| {
        heard() == Some(vec![session::RESUME.to_string()])
    });
    let stop = agent::Command::Interrupt {
        session: id.clone(),
    };
    dispatch(Command::Agent(stop), &mut state, &services, &spawner);
    assert!(!resuming(&state, &id), "an interrupt ends the wait");
}

#[test]
fn resume_with_no_agent_running_says_so_and_waits_on_nothing() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = SessionId::new("explorer-1");
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    assert!(!resuming(&state, &id));
    assert!(!state.errors.is_empty(), "the user hears why");
}

#[test]
fn write_resume_stores_the_resume_on_the_session_and_a_second_replaces_it() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    let first = json!({
        "summary": "The dock is done.",
        "done": ["the dock", "  the   prompt "],
        "needs_you": ["a thread on !44"],
        "next": ["port the Kubernetes tab"],
    });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "write_resume",
        first,
    );
    assert!(!answer.failed, "{}", answer.text);
    let open = state.session.get(&id).expect("open");
    let resume = open.resume.clone().expect("the resume");
    assert_eq!(resume.summary, "The dock is done.");
    assert_eq!(resume.done, ["the dock", "the prompt"]);
    assert_eq!(resume.needs_you, ["a thread on !44"]);
    assert_eq!(resume.next, ["port the Kubernetes tab"]);
    assert!(!open.resuming, "the wait ends when it lands");

    let second = json!({ "summary": "All pushed.", "done": [], "needs_you": [], "next": [] });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "write_resume",
        second,
    );
    assert!(!answer.failed, "{}", answer.text);
    let stored = spawner
        .block_on(services.session.store().resume_of(&id))
        .expect("read back");
    let stored = stored.expect("stored");
    assert_eq!(stored.summary, "All pushed.");
    assert!(stored.done.is_empty() && stored.needs_you.is_empty());
    assert_eq!(state.session.get(&id).unwrap().resume, Some(stored));
}

#[test]
fn write_resume_with_no_summary_writes_nothing() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = SessionId::new("explorer-1");
    let empty = json!({ "summary": "  ", "done": ["x"], "needs_you": [], "next": [] });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "write_resume",
        empty,
    );
    assert!(answer.failed);
    assert_eq!(state.session.get(&id).unwrap().resume, None);
}
