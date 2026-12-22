//! The worktree's own files listed, from the command to what lands in the state.

use super::*;

#[test]
fn the_worktrees_own_files_are_listed_and_one_that_never_changed_opens() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    worktree(&mut state, &services, &spawner);

    dispatch(
        Cmd::Workspace(workspace::Command::ListPaths),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        !s.workspace.paths().is_empty()
    });
    let paths: Vec<&str> = state
        .workspace
        .paths()
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    assert!(paths.contains(&"a.txt"), "the committed file: {paths:?}");
    assert!(
        state.workspace.own.files.is_empty(),
        "and nothing in it has changed"
    );

    dispatch(
        Cmd::Workspace(workspace::Command::OpenFile {
            at: None,
            path: "a.txt".into(),
        }),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        s.workspace.active().is_some()
    });
    let open = state.workspace.active().expect("the file is open");
    assert_eq!(open.new.text(), "one\n", "its own content, with no change");
}

#[test]
fn a_text_search_finds_its_lines_and_the_commits_are_listed() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    worktree(&mut state, &services, &spawner);

    let search = workspace::Command::SearchText {
        needle: "one".into(),
        only: Vec::new(),
    };
    dispatch(Cmd::Workspace(search), &mut state, &services, &spawner);
    until(&spawner, &services, &mut state, |s| {
        s.workspace.found.is_some()
    });
    let (asked, found) = state.workspace.found.clone().expect("found");
    assert_eq!(asked, "one");
    let at: Vec<_> = found
        .iter()
        .map(|one| (one.path.as_str(), one.line))
        .collect();
    assert!(at.contains(&("a.txt", 1)), "{at:?}");

    dispatch(
        Cmd::Workspace(workspace::Command::ListCommits),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        !s.workspace.logged.is_empty()
    });
}
