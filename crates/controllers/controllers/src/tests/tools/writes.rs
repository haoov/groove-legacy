//! What a write the agent asks for does.

mod threads;

use serde_json::json;

use super::{asked, changed, stage, waited, waiting};
use crate::tests::fixture::{self, sh, until};

#[test]
fn a_tool_groove_does_not_answer_yet_says_so() {
    let (_home, spawner, services, mut state) = crate::tests::fixture::fresh();

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        "gh-nothing",
        "get_nothing",
        json!({}),
    );
    assert!(answer.failed);
    assert!(answer.text.contains("get_nothing"), "{}", answer.text);
}

#[test]
fn a_write_runs_at_once_and_answers_its_agent() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let (id, worktree, dir) = changed(&mut state, &services, &spawner);
    stage(&dir);

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        &id,
        "git_commit",
        json!({ "worktree_id": worktree, "message": "fix: two" }),
    );
    assert!(!answer.failed, "{}", answer.text);
    assert!(waiting(&state, &id).is_empty());
    assert!(sh(std::path::Path::new(&dir), &["log", "-1", "--pretty=%s"]).contains("fix: two"));
}

#[test]
fn a_commit_with_nothing_staged_is_an_error_not_a_commit() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let (id, worktree, _) = changed(&mut state, &services, &spawner);

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        &id,
        "git_commit",
        json!({ "worktree_id": worktree, "message": "fix: three" }),
    );
    assert!(answer.failed);
    assert!(answer.text.contains("staged"), "{}", answer.text);
}

#[test]
fn every_tool_groove_lists_is_one_it_answers_and_a_write_with_nothing_to_act_on_refuses() {
    let (_home, spawner, services, mut state) = crate::tests::fixture::fresh();
    let nothing = groove_types::SessionId::new("gh-nothing");
    let session = groove_types::Session {
        id: nothing.clone(),
        title: "nothing".into(),
        task: None,
        created_at: groove_types::Timestamp::now(),
    };
    state.session.open(session, groove_types::Timestamp::now());
    let launch = state.agent.next_launch(&nothing);
    let none = Err(groove_types::Error::invalid("no terminal in this test"));
    state.agent.started(
        (nothing.clone(), launch),
        none,
        groove_types::Timestamp::now(),
    );

    let (mut unanswered, mut took_nothing) = (Vec::new(), Vec::new());
    for tool in groove_agent_service::tools::all() {
        let answer = waited(
            &mut state,
            &services,
            &spawner,
            "gh-nothing",
            tool.name,
            json!({}),
        );
        let answer = answer.unwrap_or_else(|| panic!("{} answered", tool.name));
        if answer.text.contains("answers no") || answer.text.contains("runs no") {
            unanswered.push(tool.name);
        }
        if tool.writes && !answer.failed {
            took_nothing.push(tool.name);
        }
    }
    assert!(
        took_nothing.is_empty(),
        "wrote with no argument: {took_nothing:?}"
    );
    assert!(unanswered.is_empty(), "{unanswered:?}");
}

#[test]
fn the_agent_cuts_a_second_worktree_and_gets_its_id() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let dir = fixture::worktree(&mut state, &services, &spawner);
    assert!(!dir.is_empty());
    let id = state.session.selected.clone().expect("a session");

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "add_task_worktree",
        json!({ "branch": "explorer/second", "target_branch": "main" }),
    );
    assert!(!answer.failed, "{}", answer.text);
    assert!(answer.text.contains("worktree_id"), "{}", answer.text);
    let open = state.session.get(&id).expect("the session");
    assert_eq!(open.repos.len(), 1, "the repo it already had");
    assert_eq!(open.worktrees.len(), 2, "and a second worktree on it");
}

#[test]
fn a_repo_name_two_repos_answer_to_asks_for_the_slug() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    fixture::worktree(&mut state, &services, &spawner);
    let id = state.session.selected.clone().expect("a session");
    let open = state.session.get_mut(&id).expect("the session");
    let mut twin = open.repos[0].clone();
    twin.id = groove_types::RepoId::new("twin");
    let project = twin.project.clone();
    open.repos.push(twin);

    let asks = json!({ "repo": project, "branch": "explorer/second" });
    let answer = asked(
        &mut state,
        &services,
        &spawner,
        id.as_str(),
        "add_task_worktree",
        asks,
    );
    assert!(answer.failed);
    assert!(answer.text.contains("slug"), "{}", answer.text);
}

#[test]
fn the_agent_and_the_surface_commit_through_the_same_function() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let (id, worktree, dir) = changed(&mut state, &services, &spawner);
    stage(&dir);

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        &id,
        "git_commit",
        json!({ "worktree_id": worktree, "message": "fix: from the agent" }),
    );
    assert!(!answer.failed, "{}", answer.text);
    until(&spawner, &services, &mut state, |s| {
        s.session
            .feed
            .iter()
            .any(|one| one.subject == "fix: from the agent")
    });
    let line = state
        .session
        .feed
        .iter()
        .find(|one| one.subject == "fix: from the agent")
        .expect("the commit's own line");
    assert_eq!(line.kind, groove_types::TimelineKind::Commit);
}

#[test]
fn a_write_the_forge_refuses_is_answered_and_not_left_to_the_feed() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let (id, worktree, _) = changed(&mut state, &services, &spawner);

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        &id,
        "update_mr",
        json!({ "worktree_id": worktree, "title": "feat: nothing" }),
    );
    assert!(answer.failed, "{}", answer.text);
    assert!(
        answer.text.contains("no open merge request"),
        "{}",
        answer.text
    );
    assert!(
        state.errors.is_empty(),
        "the agent hears it, the feed does not"
    );
}

#[test]
fn a_write_naming_no_worktree_runs_on_the_one_selected() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    fixture::pooled_clone(home.path());
    let (id, _, dir) = changed(&mut state, &services, &spawner);
    stage(&dir);

    let answer = asked(
        &mut state,
        &services,
        &spawner,
        &id,
        "git_commit",
        json!({ "message": "fix: one" }),
    );
    assert!(!answer.failed, "{}", answer.text);
    assert!(sh(std::path::Path::new(&dir), &["log", "-1", "--pretty=%s"]).contains("fix: one"));
}
