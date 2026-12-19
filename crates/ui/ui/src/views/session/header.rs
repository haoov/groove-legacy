//! The worktree Change follows, on its pane's status line.

use groove_controllers::session_service::Open;
use groove_ui_kit::base::style::Role;

use crate::grid::Span;
use crate::hit::{Picks, Target};

/// `groove · feat/x`, the worktree every tab follows; a click picks another.
pub(super) fn worktree(open: &Open) -> Span<'static> {
    let (repo, branch) = named(open);
    Span::thin(format!("{repo} · {branch}"), Role::Faint)
        .on(Target::Picker(Picks::Branch))
        .lit()
}

/// The repo and the branch the line names, each as it stands or as what it lacks.
fn named(open: &Open) -> (&str, &str) {
    let repo = open.selected_repo().map(|r| r.project.as_str());
    let branch = open.selected_worktree().map(|w| w.branch.as_str());
    (repo.unwrap_or("no repo"), branch.unwrap_or("no worktree"))
}
