//! The review the agent drafts through `write_review`, and the user's hand on it before it posts.

use groove_types::ReviewVerdict;
use serde_json::json;

use crate::delivery::{Command as Delivery, DraftAct};
use crate::tests::fixture::{self, pooled_clone};
use crate::tests::tools::asked;
use crate::{Command, dispatch};

#[test]
fn the_agent_drafts_the_review_and_the_user_edits_it_then_drops_it() {
    let (home, spawner, services, mut state) = fixture::fresh();
    pooled_clone(home.path());
    fixture::worktree(&mut state, &services, &spawner);
    let open = state.session.selected().expect("the session");
    let (id, worktree) = (open.session.id.clone(), open.worktrees[0].id.clone());
    let draft = json!({
        "worktree_id": worktree.as_str(),
        "verdict": "request_changes",
        "says": "The pool change undoes the fix for the sale.",
        "findings": [
            { "path": "values.yaml", "line": 12, "body": "issue (blocking): keep 64." },
            { "path": "values.yaml", "line": 30, "body": "question: staging too?" },
            { "path": "x.rs", "line": 1, "body": "   " }
        ],
    });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "write_review",
        draft,
    );
    assert!(!answer.failed, "{}", answer.text);
    let held = |state: &crate::AppState| {
        state
            .session
            .get(&id)
            .unwrap()
            .drafts
            .get(&worktree)
            .cloned()
    };
    let drafted = held(&state).expect("the draft");
    assert_eq!(drafted.verdict, ReviewVerdict::RequestChanges);
    assert_eq!(
        drafted.findings.len(),
        2,
        "a finding that says nothing is none"
    );

    for act in [DraftAct::Verdict(ReviewVerdict::Comment), DraftAct::Drop(1)] {
        dispatch(
            Command::Delivery(Delivery::Draft(act)),
            &mut state,
            &services,
            &spawner,
        );
    }
    spawner.drain(&mut state, &services);
    let edited = held(&state).expect("still drafted");
    assert_eq!(edited.verdict, ReviewVerdict::Comment);
    assert_eq!(edited.findings.len(), 1);
    let stored = spawner
        .block_on(services.session.store().drafts_of(&id))
        .unwrap();
    assert_eq!(
        stored,
        [(worktree.clone(), edited)],
        "written down as it stands"
    );

    let discard = Delivery::Draft(DraftAct::Discard);
    dispatch(Command::Delivery(discard), &mut state, &services, &spawner);
    spawner.drain(&mut state, &services);
    assert!(held(&state).is_none());
    let stored = spawner
        .block_on(services.session.store().drafts_of(&id))
        .unwrap();
    assert!(stored.is_empty(), "gone from the disk too");
}

#[test]
fn a_review_on_a_worktree_the_session_does_not_hold_is_refused() {
    let (home, spawner, services, mut state) = fixture::fresh();
    pooled_clone(home.path());
    fixture::worktree(&mut state, &services, &spawner);
    let worktree = state.session.selected().expect("the session").worktrees[0]
        .id
        .clone();
    let draft = json!({ "worktree_id": worktree.as_str(), "says": "fine" });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        "another",
        "write_review",
        draft,
    );
    assert!(answer.failed, "{}", answer.text);
}
