//! The finder's lines for each source: sections before a letter is typed, the best match first after.

use groove_controllers::AppState;
use groove_types::{FileStatus, SessionId};

use super::Source;

/// The most hits a search lists.
const SHOWN: usize = 200;

/// One thing the finder can pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// What a pick acts on: a path, a session's id, a worktree's id.
    pub key: String,
    pub label: String,
    /// A file's git status, shown as the change list shows it.
    pub status: Option<FileStatus>,
    /// A worktree with an MR.
    pub mr: bool,
    /// The session a worktree belongs to.
    pub session: Option<SessionId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Head(&'static str),
    Hit(Hit),
}

pub fn lines(app: &AppState, source: Source, query: &str) -> Vec<Line> {
    let query: String = query.split_whitespace().collect();
    let (rest, all) = match source {
        Source::Files => files(app),
        Source::Sessions => sessions(app),
        Source::Worktrees => worktrees(app),
    };
    if query.is_empty() {
        return rest;
    }
    best(all, &query).into_iter().map(Line::Hit).collect()
}

fn hit(key: &str, label: String) -> Hit {
    Hit {
        key: key.to_string(),
        label,
        status: None,
        mr: false,
        session: None,
    }
}

/// The hits whose label the query finds, the best first, their matched characters marked.
fn best(all: Vec<Hit>, query: &str) -> Vec<Hit> {
    let mut found: Vec<(i32, usize, Hit)> = all
        .into_iter()
        .filter_map(|one| {
            let sought = groove_types::sought(&one.label, query)?;
            Some((-sought.score, one.label.len(), one))
        })
        .collect();
    found.sort_by_key(|one| (one.0, one.1));
    found.into_iter().take(SHOWN).map(|one| one.2).collect()
}

/// Each section under its heading, the empty ones left out.
fn sectioned(sections: Vec<(&'static str, Vec<Hit>)>) -> Vec<Line> {
    let kept = sections.into_iter().filter(|(_, hits)| !hits.is_empty());
    kept.flat_map(|(head, hits)| {
        std::iter::once(Line::Head(head)).chain(hits.into_iter().map(Line::Hit))
    })
    .collect()
}

/// At rest the open files then the rest; searched, every file. A changed one carries its status.
fn files(app: &AppState) -> (Vec<Line>, Vec<Hit>) {
    let workspace = &app.workspace;
    let status = |path: &str| {
        let changed = workspace.files.iter().find(|one| one.path == path);
        changed.map(|one| one.status)
    };
    let file = |path: &str| Hit {
        status: status(path),
        ..hit(path, path.to_string())
    };
    let open = workspace.buffers().map(|one| one.all()).unwrap_or_default();
    let open: Vec<Hit> = open.iter().map(|one| file(&one.path)).collect();
    let is_open = |path: &str| open.iter().any(|one| one.key == path);
    let paths = workspace.paths().iter().map(|one| one.path.as_str());
    let all: Vec<Hit> = paths.map(file).collect();
    let rest: Vec<Hit> = all
        .iter()
        .filter(|one| !is_open(&one.key))
        .take(SHOWN)
        .cloned()
        .collect();
    (sectioned(vec![("open", open), ("files", rest)]), all)
}

/// At rest the open sessions then the closed ones, each by its title alone.
fn sessions(app: &AppState) -> (Vec<Line>, Vec<Hit>) {
    let open: Vec<Hit> = app
        .session
        .open
        .iter()
        .map(|one| hit(one.session.id.as_str(), one.session.title.clone()))
        .collect();
    let is_open = |id: &SessionId| app.session.open.iter().any(|one| &one.session.id == id);
    let mut closed: Vec<_> = app
        .session
        .living
        .iter()
        .filter(|one| !is_open(&one.session.id))
        .collect();
    closed.sort_by_key(|one| std::cmp::Reverse(one.opened.seconds()));
    let closed: Vec<Hit> = closed
        .into_iter()
        .map(|one| hit(one.session.id.as_str(), one.session.title.clone()))
        .collect();
    let all = open.iter().chain(closed.iter()).cloned().collect();
    (sectioned(vec![("open", open), ("closed", closed)]), all)
}

/// The selected session's worktrees as `repo/branch`, marked when it has an MR.
fn worktrees(app: &AppState) -> (Vec<Line>, Vec<Hit>) {
    let Some(open) = app.session.selected() else {
        return (Vec::new(), Vec::new());
    };
    let all: Vec<Hit> = open
        .worktrees
        .iter()
        .map(|one| {
            let repo = one.repo.as_str().rsplit('/').next().unwrap_or_default();
            Hit {
                mr: app
                    .delivery
                    .row(&one.id, open.status_of(&one.id))
                    .mr
                    .is_some(),
                session: Some(open.session.id.clone()),
                ..hit(one.id.as_str(), format!("{repo}/{}", one.branch))
            }
        })
        .collect();
    (all.iter().cloned().map(Line::Hit).collect(), all)
}
