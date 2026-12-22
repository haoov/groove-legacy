//! What stands on the files themselves.

use groove_agent_service::Call;
use groove_agent_service::tools::answers;
use groove_workspace_service::{opened, opened_at};

use crate::{AppState, Continuation, Services, Spawner};

/// One file of a worktree as it stands on disk, or as one commit left it.
pub(super) fn read(state: &AppState, spawner: &dyn Spawner, call: Call) {
    let Some(worktree) = super::worktree(state, &call) else {
        return call.reply.failed(super::NO_WORKTREE);
    };
    let Some(path) = call.text("path").map(str::to_string) else {
        return call.reply.failed("read_file needs the path of a file");
    };
    if leaves(&path) {
        return call
            .reply
            .failed("read_file reads only a relative path inside the worktree");
    }
    let commit = call.text("commit").map(str::to_string);
    if commit.as_deref().is_some_and(|sha| !is_sha(sha)) {
        return call.reply.failed("read_file takes a commit as its hex sha");
    }
    let reply = call.reply;
    spawner.spawn(Box::pin(async move {
        let dir = std::path::PathBuf::from(&worktree.path);
        let read = match &commit {
            Some(sha) => opened_at(&dir, sha, &path).await,
            None => opened(&dir, &path, groove_workspace_service::HEAD).await,
        };
        Box::new(
            move |_: &mut AppState, _: &Services, _: &dyn Spawner| match read {
                Ok(file) => reply.json(&answers::file(&path, commit.as_deref(), &file.new.text())),
                Err(e) => reply.failed(e.message),
            },
        ) as Continuation
    }));
}

/// Whether `path` is absolute or climbs out with `..`.
fn leaves(path: &str) -> bool {
    use std::path::Component;
    std::path::Path::new(path)
        .components()
        .any(|part| !matches!(part, Component::Normal(_) | Component::CurDir))
}

fn is_sha(sha: &str) -> bool {
    (4..=64).contains(&sha.len()) && sha.chars().all(|c| c.is_ascii_hexdigit())
}
