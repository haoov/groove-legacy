//! What the palette lists: one group per capability, in the order it shows them.

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command, session};
use groove_types::Section;

use super::{Action, Entry};

pub fn entries(app: &AppState) -> Vec<Entry> {
    let mut out = vec![
        Entry::command(
            "Session",
            "New explorer",
            Command::Session(session::Command::OpenExplorer { title: None }),
        ),
        Entry {
            group: "Config",
            label: "Settings".into(),
            run: super::Run::Settings,
        },
    ];
    if !app.session.living.is_empty() {
        out.push(Entry::flow(
            "Session",
            "Force delete session",
            Action::ForceDelete,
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

/// What can be done to the session's repos.
fn repos(open: &Open) -> Vec<Entry> {
    let mut out = vec![Entry::flow("Session", "Add repo", Action::AddRepo)];
    if !open.repos.is_empty() {
        out.push(Entry::flow("Session", "Add worktree", Action::AddWorktree));
        out.push(Entry::flow("Session", "Remove repo", Action::RemoveRepo));
    }
    out
}

/// Attach while Groove knows a context; detach while the session holds one.
fn clusters(app: &AppState, open: &Open) -> Vec<Entry> {
    let mut out = Vec::new();
    if !app.config.clusters().is_empty() {
        out.push(Entry::flow(
            "Session",
            "Attach cluster",
            Action::AttachCluster,
        ));
    }
    if open.holds_clusters() {
        out.push(Entry::flow(
            "Session",
            "Detach cluster",
            Action::DetachCluster,
        ));
    }
    out
}

fn worktrees(open: &Open) -> Vec<Entry> {
    let mut out = Vec::new();
    if !open.worktrees.is_empty() {
        out.push(Entry::flow(
            "Session",
            "Close worktree",
            Action::CloseWorktree,
        ));
        out.push(Entry::flow(
            "Session",
            "Force close worktree",
            Action::ForceCloseWorktree,
        ));
    }
    out
}

/// The session thrown away: here alone for a task's, with its name for an explorer.
fn owned(open: &Open) -> Vec<Entry> {
    if open.session.task.is_some() {
        let away = session::Command::DeleteLocal {
            session: open.session.id.clone(),
        };
        let delete = "Delete the session locally";
        return vec![Entry::command("Session", delete, Command::Session(away))];
    }
    vec![
        Entry::flow("Session", "Rename explorer", Action::RenameExplorer),
        Entry::command(
            "Session",
            "Delete session",
            Command::Session(session::Command::Delete {
                session: open.session.id.clone(),
            }),
        ),
    ]
}

/// Closing this session, and switching to another open one.
fn sessions(open: &Open) -> Vec<Entry> {
    let id = open.session.id.clone();
    let mut out = vec![Entry::command(
        "Session",
        "Close session",
        Command::Session(session::Command::Close {
            session: id.clone(),
        }),
    )];
    out.extend(placed(open));
    out
}

/// Pausing or resuming the session, and putting it on top of its section.
fn placed(open: &Open) -> Vec<Entry> {
    let place = |section, index| {
        Command::Session(session::Command::Place {
            session: open.session.id.clone(),
            section,
            index,
        })
    };
    let section = open.state.section;
    let (label, other) = match section {
        Section::Active => ("Pause session", Section::Paused),
        Section::Paused => ("Resume session", Section::Active),
    };
    vec![
        Entry::command("Session", label, place(other, 0)),
        Entry::command("Session", "Move to top", place(section, 0)),
    ]
}
