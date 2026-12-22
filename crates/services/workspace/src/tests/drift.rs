use groove_types::ApprovalId;

use crate::{Slot, State, prepare};

fn key() -> (String, String, String) {
    ("hub".into(), "argocd".into(), "shop".into())
}

fn pairs() -> Vec<(String, String, String)> {
    let path = "argo/shop/Deployment/web.yaml".to_string();
    vec![(path, "replicas: 2\n".into(), "replicas: 3\n".into())]
}

#[test]
fn a_drift_takes_its_own_slot_and_leaves_the_worktree_s_change_writable() {
    let mut state = State::default();
    state.drifted((key(), "7".into()), prepare(pairs()));
    assert!(!state.readonly(), "the worktree's change stays writable");
    assert!(state.own.files.is_empty() && state.own.changes.is_empty());
    let drift = state.diff(Slot::Drift);
    assert_eq!(drift.files.len(), 1);
    assert!(!drift.changes.is_empty());
    assert_eq!(
        drift.changes.focused(),
        Some("argo/shop/Deployment/web.yaml")
    );
    assert_eq!(state.drift(), Some((&key(), "7")));
    let coloured = drift.coloured.contains_key("argo/shop/Deployment/web.yaml");
    assert!(coloured, "both sides come coloured with the drift");
}

#[test]
fn leaving_the_drift_empties_its_slot_only() {
    let mut state = State::default();
    state.drifted((key(), "7".into()), prepare(pairs()));
    assert!(state.undrift());
    assert!(state.diff(Slot::Drift).changes.is_empty());
    assert!(!state.undrift(), "nothing to leave twice");
}

#[test]
fn an_application_with_nothing_differing_is_in_sync() {
    let mut state = State::default();
    state.drifted((key(), "7".into()), prepare(Vec::new()));
    assert!(state.drift.as_ref().expect("a drift").empty());
}

#[test]
fn a_drift_and_a_cluster_write_each_keep_their_own_slot() {
    let mut state = State::default();
    state.drifted((key(), "7".into()), prepare(pairs()));
    state.review(&ApprovalId::new("one"), prepare(Vec::new()));
    assert_eq!(state.drift(), Some((&key(), "7")), "the drift stays");
    assert_eq!(state.reviewed(), Some("one"));
    assert!(state.diff(Slot::Write).changes.is_empty());
    assert!(!state.diff(Slot::Drift).changes.is_empty());
    state.drifted((key(), "8".into()), prepare(pairs()));
    assert_eq!(
        state.drift(),
        Some((&key(), "8")),
        "read again at its version"
    );
}
