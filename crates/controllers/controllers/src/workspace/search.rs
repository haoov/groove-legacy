//! The worktree's paths, walked off the main thread.

use crate::{AppState, Continuation, Services, Spawner};

/// Every file of the selected worktree, for the path term to narrow by.
pub(super) fn list_paths(state: &mut AppState, spawner: &dyn Spawner) {
    let Some(worktree) = state.session.selected_worktree() else {
        return;
    };
    let (id, dir) = (worktree.id.clone(), worktree.dir());
    if state.workspace.walking {
        return;
    }
    state.workspace.walking = true;
    spawner.spawn(Box::pin(async move {
        let read = groove_workspace_service::paths(&dir).await;
        Box::new(
            move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
                state.workspace.walking = false;
                let selected = state.session.selected_worktree().map(|one| &one.id);
                match read {
                    Ok(_) if selected.is_none() => {}
                    Ok(_) if selected != Some(&id) => list_paths(state, spawner),
                    Ok(paths) => state.workspace.set_paths(paths),
                    Err(e) => state.failed(e),
                }
            },
        ) as Continuation
    }));
}

/// One file's lines from `from` on, read off the main thread.
pub(super) fn peek(state: &mut AppState, spawner: &dyn Spawner, (path, from): (String, usize)) {
    let Some(dir) = state.session.selected_worktree().map(|one| one.dir()) else {
        return;
    };
    let held = state.workspace.peeked.as_ref();
    if held.is_some_and(|one| one.path == path && one.from == from) {
        return;
    }
    spawner.spawn(Box::pin(async move {
        let peeked = groove_workspace_service::peek(&dir, &path, from).await;
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            state.workspace.peeked = Some(peeked);
        }) as Continuation
    }));
}

/// The worktree's lines that hold `needle`; a later search overtakes this one.
pub(super) fn text(
    state: &mut AppState,
    spawner: &dyn Spawner,
    (needle, only): (String, Vec<String>),
) {
    let Some(dir) = state.session.selected_worktree().map(|one| one.dir()) else {
        return;
    };
    state.workspace.searching += 1;
    let asked = state.workspace.searching;
    if needle.is_empty() {
        state.workspace.found = None;
        return;
    }
    spawner.spawn(Box::pin(async move {
        let found = groove_workspace_service::search_text(&dir, &needle, &only).await;
        Box::new(move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
            if state.workspace.searching != asked {
                return;
            }
            match found {
                Ok(lines) => state.workspace.found = Some((needle, lines)),
                Err(e) => state.failed(e),
            }
        }) as Continuation
    }));
}

/// The branch's commits, newest first.
pub(super) fn commits(state: &mut AppState, spawner: &dyn Spawner) {
    let Some(worktree) = state.session.selected_worktree() else {
        return;
    };
    let (dir, base) = (worktree.dir(), worktree.base_ref.clone());
    spawner.spawn(Box::pin(async move {
        let max = groove_workspace_service::COMMITS_MAX;
        let read = groove_workspace_service::commits(&dir, base.as_deref(), max).await;
        Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| match read {
                Ok(commits) => state.workspace.logged = commits,
                Err(e) => state.failed(e),
            },
        ) as Continuation
    }));
}
