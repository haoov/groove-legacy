//! The Diff and Files sidebars' lists: the change's files, the threads, the worktree's tree.

pub(crate) mod explorer;
pub(crate) mod moded;
pub(crate) mod rows;
mod tree;
pub(crate) mod walked;

pub(crate) use tree::reads_as;

use groove_controllers::AppState;
use groove_controllers::workspace::Slot;
use groove_types::FileDiff;

use crate::Ui;

/// Whether the list is the whole worktree, which a query flattens back to matches.
pub(crate) fn browsing(ui: &Ui) -> bool {
    ui.session.view == super::View::Files
}

/// Whether the explorer still needs the worktree walked before it can draw a tree.
pub(crate) fn needs_walk(app: &AppState, ui: &Ui) -> bool {
    browsing(ui) && holds(app) && app.workspace.paths().is_empty() && !app.workspace.walking
}

fn holds(app: &AppState) -> bool {
    app.session.selected_worktree().is_some()
}

/// What the tree has to say instead of rows.
fn empty(app: &AppState) -> &'static str {
    match (holds(app), app.workspace.walking) {
        (false, _) => "no worktree to read",
        (true, true) => "reading the worktree…",
        (true, false) => "nothing in this worktree",
    }
}

/// The files of `slot`'s change: the worktree's the session points at, never another's.
pub(crate) fn changed(app: &AppState, slot: Slot) -> &[FileDiff] {
    if slot != Slot::Worktree {
        return &app.workspace.diff(slot).files;
    }
    let selected = app.session.selected_worktree().map(|worktree| &worktree.id);
    app.workspace.files_of(selected)
}

/// Whether a thread of the MR, or a finding of its draft, stands on a file.
pub(super) fn noted(app: &AppState, path: &str) -> bool {
    use crate::views::session::mr::{draft_of, read};
    let on = |note: &groove_types::MrNote| {
        let at = note.position.as_ref().filter(|_| note.resolvable);
        at.and_then(|one| one.new_path.as_deref()) == Some(path)
    };
    let threads = read(app).map_or(&[][..], |one| &one.threads[..]);
    let found = draft_of(app).is_some_and(|one| one.findings.iter().any(|at| at.path == path));
    found || threads.iter().any(|one| one.notes.first().is_some_and(on))
}
