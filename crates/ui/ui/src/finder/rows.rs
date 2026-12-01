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
    /// A word at the right: `MR` on a worktree with one, a found line's number, a commit's sha.
    pub note: String,
    /// The line a text was found on, counted from 1.
    pub line: Option<u32>,
    /// The session a worktree belongs to.
    pub session: Option<SessionId>,
    /// A context's colour, as Settings gives it.
    pub hue: Option<groove_ui_kit::base::style::Role>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Head(String),
    Hit(Hit),
}

/// How many lines a found line's preview keeps above it.
pub const ABOVE: usize = 5;

pub fn lines(app: &AppState, source: Source, query: &str, recent: &[String]) -> Vec<Line> {
    if source == Source::Text {
        return text(app, query);
    }
    let query: String = query.split_whitespace().collect();
    let (rest, all) = match source {
        Source::Files => files(app),
        Source::Text => (Vec::new(), Vec::new()),
        Source::Commits => commits(app),
        Source::Cluster => (Vec::new(), Vec::new()),
        Source::Kinds => {
            let all = super::kube::kinds(app);
            (all.iter().cloned().map(Line::Hit).collect(), all)
        }
        Source::Sessions => sessions(app),
        Source::Worktrees => worktrees(app),
    };
    if query.is_empty() {
        return recent_first(rest, &all, recent);
    }
    best(all, &query).into_iter().map(Line::Hit).collect()
}

/// The hits picked lately under RECENT, newest first, then the sections without them.
fn recent_first(rest: Vec<Line>, all: &[Hit], recent: &[String]) -> Vec<Line> {
    let found = |key: &String| all.iter().find(|one| one.key == *key).cloned();
    let picked: Vec<Hit> = recent.iter().filter_map(found).collect();
    if picked.is_empty() {
        return rest;
    }
    let lately =
        |line: &Line| matches!(line, Line::Hit(hit) if picked.iter().any(|one| one.key == hit.key));
    let others: Vec<Line> = rest.into_iter().filter(|line| !lately(line)).collect();
    let mut out = vec![Line::Head("recent".into())];
    out.extend(picked.into_iter().map(Line::Hit));
    if matches!(others.first(), Some(Line::Hit(_))) {
        out.push(Line::Head("all".into()));
    }
    out.extend(others);
    headed_only(out)
}

/// The lines without a heading left with nothing under it.
pub(super) fn headed_only(lines: Vec<Line>) -> Vec<Line> {
    let kept = lines.iter().enumerate().filter(|(at, line)| match line {
        Line::Head(_) => matches!(lines.get(at + 1), Some(Line::Hit(_))),
        Line::Hit(_) => true,
    });
    kept.map(|(_, line)| line.clone()).collect()
}

fn hit(key: &str, label: String) -> Hit {
    Hit {
        key: key.to_string(),
        label,
        status: None,
        note: String::new(),
        line: None,
        session: None,
        hue: None,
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
        std::iter::once(Line::Head(head.to_string())).chain(hits.into_iter().map(Line::Hit))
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
                note: match app.delivery.row(&one.id, open.status_of(&one.id)).mr {
                    Some(_) => "MR".to_string(),
                    None => String::new(),
                },
                session: Some(open.session.id.clone()),
                ..hit(one.id.as_str(), format!("{repo}/{}", one.branch))
            }
        })
        .collect();
    (all.iter().cloned().map(Line::Hit).collect(), all)
}

/// The lines the last search found for the query, under the file each stands in.
fn text(app: &AppState, query: &str) -> Vec<Line> {
    let Some((_, found)) = app
        .workspace
        .found
        .as_ref()
        .filter(|_| !query.trim().is_empty())
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for one in found {
        let new_file = !matches!(out.last(), Some(Line::Hit(last)) if last.key == one.path);
        if new_file {
            out.push(Line::Head(one.path.clone()));
        }
        out.push(Line::Hit(Hit {
            line: Some(one.line),
            note: one.line.to_string(),
            ..hit(&one.path, one.text.trim().to_string())
        }));
    }
    out
}

/// The branch's commits, newest first, by their subject.
fn commits(app: &AppState) -> (Vec<Line>, Vec<Hit>) {
    let all: Vec<Hit> = app
        .workspace
        .logged
        .iter()
        .map(|one| {
            let subject = one.message.lines().next().unwrap_or_default().to_string();
            Hit {
                note: one.short_sha.clone(),
                ..hit(&one.sha, subject)
            }
        })
        .collect();
    (all.iter().cloned().map(Line::Hit).collect(), all)
}

/// The paths FILES lists for `query`, every one of them; none when the query is empty.
pub fn listed_paths(app: &AppState, query: &str) -> Vec<String> {
    let query: String = query.split_whitespace().collect();
    if query.is_empty() {
        return Vec::new();
    }
    let paths = app.workspace.paths().iter().map(|one| one.path.as_str());
    paths
        .filter(|path| groove_types::sought(path, &query).is_some())
        .map(str::to_string)
        .collect()
}
