//! The session's own commands: itself, its repos, worktrees and clusters.

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command, session};
use groove_types::Section;

use super::{Action, Entry, Run};

pub fn entries(app: &AppState) -> Vec<Entry> {
    let explorer = session::Command::OpenExplorer { title: None };
    let mut out = vec![
        Entry::command("session new", "New explorer", Command::Session(explorer)),
        Entry::of("settings", "Settings", Run::Settings),
    ];
    if !app.session.living.is_empty() {
        let force = Action::ForceDelete;
        out.push(Entry::flow(
            "session delete --force",
            "Force delete session",
            force,
        ));
    }
    let Some(open) = app.session.selected() else {
        out.extend(super::actions::actions(app));
        return out;
    };
    out.extend(repos(open));
    out.extend(worktrees(open));
    out.extend(clusters(app, open));
    out.extend(owned(open));
    out.extend(sessions(open));
    out.extend(super::actions::actions(app));
    out
}

fn repos(open: &Open) -> Vec<Entry> {
    let mut out = vec![Entry::flow("repo add", "Add repo", Action::AddRepo)];
    if !open.repos.is_empty() {
        out.push(Entry::flow(
            "worktree add",
            "Add worktree",
            Action::AddWorktree,
        ));
        out.push(Entry::flow(
            "repo remove",
            "Remove repo",
            Action::RemoveRepo,
        ));
    }
    out
}

/// Attach while Groove knows a context; detach while the session holds one.
fn clusters(app: &AppState, open: &Open) -> Vec<Entry> {
    let mut out = Vec::new();
    if !app.config.clusters().is_empty() {
        let attach = Action::AttachCluster;
        out.push(Entry::flow("cluster attach", "Attach cluster", attach));
    }
    if open.holds_clusters() {
        let detach = Action::DetachCluster;
        out.push(Entry::flow("cluster detach", "Detach cluster", detach));
    }
    out
}

fn worktrees(open: &Open) -> Vec<Entry> {
    if open.worktrees.is_empty() {
        return Vec::new();
    }
    let force = Action::ForceCloseWorktree;
    vec![
        Entry::flow("worktree close", "Close worktree", Action::CloseWorktree),
        Entry::flow("worktree close --force", "Force close worktree", force),
    ]
}

/// The session thrown away: here alone for a task's, with its name for an explorer.
fn owned(open: &Open) -> Vec<Entry> {
    if open.session.task.is_some() {
        return vec![Entry::command(
            "session delete",
            "Delete the session locally",
            away(open),
        )];
    }
    let delete = away(open);
    vec![
        Entry::flow("session rename", "Rename explorer", Action::RenameExplorer),
        Entry::command("session delete", "Delete session", delete),
    ]
}

/// What `session delete` sends: a task's session deleted here alone, an explorer for good.
pub fn away(open: &Open) -> Command {
    let session = open.session.id.clone();
    match open.session.task {
        Some(_) => Command::Session(session::Command::DeleteLocal { session }),
        None => Command::Session(session::Command::Delete { session }),
    }
}

/// Closing this session, pausing or resuming it, and putting it on top of its section.
fn sessions(open: &Open) -> Vec<Entry> {
    let place = |section, index| {
        Command::Session(session::Command::Place {
            session: open.session.id.clone(),
            section,
            index,
        })
    };
    let close = session::Command::Close {
        session: open.session.id.clone(),
    };
    let section = open.state.section;
    let (path, label, other) = match section {
        Section::Active => ("session pause", "Pause session", Section::Paused),
        Section::Paused => ("session resume", "Resume session", Section::Active),
    };
    vec![
        Entry::command("session close", "Close session", Command::Session(close)),
        Entry::command(path, label, place(other, 0)),
        Entry::command("session top", "Move to top", place(section, 0)),
    ]
}
