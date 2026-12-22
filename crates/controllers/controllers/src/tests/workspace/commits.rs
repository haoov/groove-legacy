//! A commit shown by its sha, and the writes it refuses.

use groove_types::{Caret, Edit, Motion};

use super::*;

/// The fixture with a worktree on its seed commit.
fn logged() -> (
    tempfile::TempDir,
    SyncSpawner,
    crate::AppState,
    Services,
    std::path::PathBuf,
) {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    let dir = worktree(&mut state, &services, &spawner);
    (home, spawner, state, services, dir.into())
}

/// The sha `back` commits under the worktree's head.
fn head(dir: &std::path::Path, back: usize) -> String {
    sh(dir, &["rev-parse", &format!("HEAD~{back}")])
        .trim()
        .to_string()
}

#[test]
fn a_commit_opened_shows_what_it_changed() {
    let (_home, spawner, mut state, services, dir) = logged();
    std::fs::write(dir.join("b.txt"), "b\n").unwrap();
    sh(&dir, &["add", "."]);
    sh(&dir, &["commit", "-m", "second"]);
    let sha = head(&dir, 0);

    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenCommit { sha: sha.clone() },
    );
    assert!(state.errors.is_empty(), "{:?}", state.errors);
    assert_eq!(
        state.workspace.commit.as_ref().map(|one| one.sha.clone()),
        Some(sha)
    );
    assert!(state.workspace.readonly(), "a commit is never written");
    let paths: Vec<&str> = state
        .workspace
        .own
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(paths, ["b.txt"], "the file the commit added");
}

#[test]
fn nothing_writes_while_a_commit_is_shown() {
    let (_home, spawner, mut state, services, dir) = logged();
    let file = dir.join("a.txt");
    std::fs::write(&file, "one\ntwo\n").unwrap();
    send(&mut state, &services, &spawner, workspace::Command::Load);
    let sha = head(&dir, 0);
    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenCommit { sha },
    );

    for one in [
        workspace::Command::Edit(Edit::Insert("x".into())),
        workspace::Command::SaveFile,
    ] {
        send(&mut state, &services, &spawner, one);
    }
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "one\ntwo\n",
        "the worktree is untouched"
    );
    assert!(state.errors.is_empty(), "{:?}", state.errors);
}

#[test]
fn leaving_the_commit_brings_the_working_tree_back() {
    let (_home, spawner, mut state, services, dir) = logged();
    std::fs::write(dir.join("a.txt"), "one\ntwo\n").unwrap();
    send(&mut state, &services, &spawner, workspace::Command::Load);
    let sha = head(&dir, 0);
    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenCommit { sha },
    );
    assert!(state.workspace.readonly());

    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::LeaveCommit,
    );
    assert!(!state.workspace.readonly(), "the working tree is writable");
    assert_eq!(changed(&state), [("a.txt".to_string(), Some(false))]);

    dispatch(
        Cmd::Workspace(workspace::Command::OpenFile {
            path: "a.txt".into(),
            at: None,
        }),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        s.workspace.active().is_some()
    });
    edit(
        &mut state,
        &services,
        &spawner,
        &[
            Edit::Move(Motion::To(Caret::new(0, 0))),
            Edit::Insert("x".into()),
        ],
    );
    assert_eq!(buffer(&state), "xone\ntwo\n", "and takes an edit again");
}

#[test]
fn a_shown_commit_leaves_the_open_files_as_the_disk_holds_them() {
    let (_home, spawner, mut state, services, dir) = logged();
    std::fs::write(dir.join("a.txt"), "second\n").unwrap();
    sh(&dir, &["commit", "-am", "second"]);
    std::fs::write(dir.join("a.txt"), "working\n").unwrap();
    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenFile {
            path: "a.txt".into(),
            at: None,
        },
    );
    let sha = head(&dir, 0);

    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenCommit { sha },
    );
    assert_eq!(buffer(&state), "working\n", "the open file is the disk's");
    let rows = state
        .workspace
        .own
        .changes
        .get("a.txt")
        .expect("the commit's change");
    assert!(
        rows.texts().any(|line| line == "second"),
        "the stream is the commit's"
    );
}

#[test]
fn of_two_commits_clicked_in_a_row_the_second_is_shown() {
    let (_home, spawner, mut state, services, dir) = logged();
    std::fs::write(dir.join("b.txt"), "b\n").unwrap();
    sh(&dir, &["add", "."]);
    sh(&dir, &["commit", "-m", "second"]);
    let (second, first) = (head(&dir, 0), head(&dir, 1));
    for sha in [first, second.clone()] {
        let open = Cmd::Workspace(workspace::Command::OpenCommit { sha });
        dispatch(open, &mut state, &services, &spawner);
    }
    until(&spawner, &services, &mut state, |s| s.pending.is_empty());
    let shown = state.workspace.commit.as_ref().map(|one| one.sha.clone());
    assert_eq!(shown, Some(second));
}

#[test]
fn a_short_sha_a_forge_gives_opens_its_commit() {
    let (_home, spawner, mut state, services, dir) = logged();
    std::fs::write(dir.join("b.txt"), "b\n").unwrap();
    sh(&dir, &["add", "."]);
    sh(&dir, &["commit", "-m", "second"]);
    let sha = head(&dir, 0);
    let short = sha[..7].to_string();
    send(
        &mut state,
        &services,
        &spawner,
        workspace::Command::OpenCommit { sha: short },
    );
    assert!(state.errors.is_empty(), "{:?}", state.errors);
    let shown = state
        .workspace
        .commit
        .as_ref()
        .expect("the commit is shown");
    assert_eq!(shown.message, "second");
}
