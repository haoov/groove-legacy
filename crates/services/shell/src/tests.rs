//! A session's one terminal: opened, replaced, exited, ended.

use groove_types::SessionId;

use crate::{Event, State, apply};

fn session() -> SessionId {
    SessionId::new("s")
}

#[test]
fn a_new_terminal_replaces_the_one_the_session_held() {
    let mut state = State::default();
    let (one, gone) = state.reserve(&session());
    assert!(gone.is_none());
    let (two, gone) = state.reserve(&session());
    assert_eq!(gone.map(|one| one.id), Some(one), "the first handed over");
    assert_eq!(state.shell(&session()).map(|one| one.id), Some(two));
}

#[test]
fn a_late_close_leaves_the_terminal_that_replaced_it() {
    let mut state = State::default();
    let (one, _) = state.reserve(&session());
    let (two, _) = state.reserve(&session());
    assert!(state.close(&session(), one).is_none());
    assert!(state.close(&session(), two).is_some());
    assert!(state.shell(&session()).is_none());
}

#[test]
fn a_terminal_that_exited_keeps_its_place_with_its_code() {
    let mut state = State::default();
    let (id, _) = state.reserve(&session());
    assert!(state.live(&session()));
    let exited = Event::Exited {
        session: session(),
        id,
        code: 3,
    };
    apply(&mut state, exited);
    assert_eq!(state.shell(&session()).unwrap().exited, Some(3));
    assert!(!state.live(&session()), "an exited terminal is not live");
}

#[test]
fn ending_a_session_hands_over_its_terminal() {
    let mut state = State::default();
    state.reserve(&session());
    assert!(state.end(&session()).is_some());
    assert!(state.shell(&session()).is_none());
    assert!(state.end(&SessionId::new("gone")).is_none());
}
