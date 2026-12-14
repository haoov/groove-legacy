//! A command the agent proposes: answered at once, nothing run until the user does.

use serde_json::json;

use super::asked;
use crate::tests::fixture;

#[test]
fn a_proposed_command_is_answered_at_once_and_nothing_runs() {
    let (_home, spawner, services, mut state) = fixture::fresh();
    let session = fixture::explorer(&mut state, &services, &spawner);
    let line = json!({ "line": "kubectl get pods", "reason": "the pods of prod" });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        session.as_str(),
        "propose_command",
        line,
    );
    assert!(!answer.failed, "{}", answer.text);
    assert!(answer.text.contains("Do not wait"), "{}", answer.text);
    assert!(state.shell.shells(&session).is_none(), "no terminal opens");
}
