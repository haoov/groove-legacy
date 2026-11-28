//! A task bound to an explorer in place, by its agent.

use groove_agent_service::{Answer, Call, Reply};
use groove_types::SessionId;
use serde_json::json;

use super::settled;
use crate::tests::fixture::{self, worktree};
use crate::{AppState, Services, SyncSpawner};

const ISSUE: &str = "https://github.com/haoov/groove/issues/50";

/// The explorer, its writes let through, beside a GitHub source that answers.
struct Exploring {
    _home: tempfile::TempDir,
    _runtime: tokio::runtime::Runtime,
    _server: wiremock::MockServer,
    state: AppState,
    services: Services,
    spawner: SyncSpawner,
    id: SessionId,
}

fn exploring() -> Exploring {
    let (runtime, server) = crate::tests::tasks::answering();
    let (home, spawner, services, mut state) = fixture::fresh();
    fixture::pooled_clone(home.path());
    let host = format!("http://{}", server.address());
    state.config.config.as_mut().expect("a config").github =
        Some(serde_json::from_value(crate::tests::tasks::source(&host)).expect("the source"));
    worktree(&mut state, &services, &spawner);
    let id = state.session.selected.clone().expect("the explorer");
    let on = crate::agent::Command::AutoApprove {
        session: id.clone(),
        on: true,
    };
    crate::dispatch(crate::Command::Agent(on), &mut state, &services, &spawner);
    Exploring {
        _home: home,
        _runtime: runtime,
        _server: server,
        state,
        services,
        spawner,
        id,
    }
}

/// The tool called, and its answer once the read and the write behind it have landed.
fn bound(at: &mut Exploring, task: &str) -> Answer {
    let from = at.id.clone();
    bound_from(at, &from, task)
}

fn bound_from(at: &mut Exploring, from: &SessionId, task: &str) -> Answer {
    let (reply, mut answered) = Reply::new();
    let call = Call {
        session: from.as_str().to_string(),
        tool: "bind_task".into(),
        arguments: json!({ "task": task }),
        reply,
    };
    crate::tools::answer(&mut at.state, &at.services, &at.spawner, call);
    settled(&at.spawner, &at.services, &mut at.state, &mut answered)
}

const TASK: &str = "gh-haoov-groove-50";

#[test]
fn an_explorer_bound_keeps_its_id_and_its_agent_and_renames_its_branch() {
    let mut at = exploring();
    let id = at.id.clone();
    let before = at.state.session.get(&id).expect("open").worktrees[0].clone();

    let answer = bound(&mut at, ISSUE);
    assert!(!answer.failed, "{}", answer.text);
    assert!(answer.text.contains(TASK), "{}", answer.text);
    assert_eq!(at.state.session.selected.as_ref(), Some(&id));
    assert!(at.state.agent.agent(&id).is_some(), "its agent runs on");

    let open = at.state.session.get(&id).expect("the same session");
    assert!(open.session.task.is_some());
    assert_eq!(open.session.title, "Harden Groove");
    let after = &open.worktrees[0];
    assert!(!after.branch.starts_with("explorer/"), "{}", after.branch);
    assert!(after.path.contains(&format!("/{id}/")), "{}", after.path);
    assert!(!std::path::Path::new(&before.path).exists(), "moved");
    let branch = crate::tests::fixture::sh(
        std::path::Path::new(&after.path),
        &["rev-parse", "--abbrev-ref", "HEAD"],
    );
    assert_eq!(branch.trim(), after.branch, "git agrees");

    let store = at.services.session.store();
    let row = at.spawner.block_on(store.get(&id)).expect("a read");
    assert!(row.expect("the row").task.is_some(), "written down");
}

#[test]
fn a_session_with_a_task_is_refused() {
    let mut at = exploring();
    let first = bound(&mut at, ISSUE);
    assert!(!first.failed, "{}", first.text);

    let again = bound(&mut at, ISSUE);
    assert!(again.failed, "{}", again.text);
    assert!(again.text.contains("has none"), "{}", again.text);
}

#[test]
fn a_reference_that_names_no_task_is_refused_before_anything_is_read() {
    let mut at = exploring();
    let answer = bound(&mut at, "the auth refresh task");
    assert!(answer.failed, "{}", answer.text);
    let open = at.state.session.get(&at.id).expect("open");
    assert!(open.session.task.is_none());
}

#[test]
fn a_task_another_session_already_works_is_refused() {
    let mut at = exploring();
    let explorer = at.id.clone();
    for command in [
        crate::task::Command::Load,
        crate::task::Command::Open {
            short_id: TASK.into(),
        },
    ] {
        crate::dispatch(
            crate::Command::Task(command),
            &mut at.state,
            &at.services,
            &at.spawner,
        );
        crate::tests::fixture::until(&at.spawner, &at.services, &mut at.state, |s| {
            !s.task.tasks.is_empty()
        });
    }
    assert!(at.state.session.open.len() >= 2, "the task has its own");

    let answer = bound_from(&mut at, &explorer, ISSUE);
    assert!(answer.failed, "{}", answer.text);
    assert!(answer.text.contains("already works"), "{}", answer.text);
    let open = at.state.session.get(&explorer).expect("open");
    assert!(open.session.task.is_none());
}

#[test]
fn a_move_that_fails_leaves_the_explorer_and_its_branch_as_they_were() {
    let mut at = exploring();
    let id = at.id.clone();
    let before = at.state.session.get(&id).expect("open").worktrees[0].clone();
    let project = std::path::Path::new(&before.path).ancestors().nth(2);
    std::fs::write(project.expect("its project").join("feat"), "in the way").unwrap();

    let answer = bound(&mut at, ISSUE);
    assert!(answer.failed, "{}", answer.text);
    let open = at.state.session.get(&id).expect("the explorer stays");
    assert!(open.session.task.is_none());
    assert_eq!(open.worktrees[0], before, "its worktree as it was");
    let branch = crate::tests::fixture::sh(
        std::path::Path::new(&before.path),
        &["rev-parse", "--abbrev-ref", "HEAD"],
    );
    assert_eq!(branch.trim(), before.branch, "on its own branch again");
}
