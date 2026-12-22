//! The `?` line: a source named first, then what it finds, one row a hit.

use groove_controllers::{AppState, Command, workspace};
use groove_types::{SessionId, WorktreeId};

use super::{Hit, Line, Picked, Recent, Source, kube, lines};
use crate::views::session::resources::{How, ScopeLine, WHOLE_MARK, WHOLE_NAME};

/// One row the line lists, and what Enter does with it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: String,
    pub detail: String,
    pub then: Then,
}

/// A row's pick, the line it leaves to go on, or both.
#[derive(Debug, Clone, PartialEq)]
pub enum Then {
    Pick(Picked),
    Fill(String),
    Both(Picked, String),
}

/// The source the line names and what it seeks; none while its first word is unfinished.
pub fn sought(text: &str) -> Option<(Source, &str)> {
    let (word, rest) = text.trim_start().split_once(' ')?;
    Some((Source::named(word)?, rest.trim_start()))
}

/// The sources the first word starts, else what the source finds.
pub fn rows(app: &AppState, recent: &Recent, text: &str) -> Vec<Row> {
    let Some((source, query)) = sought(text) else {
        return sources(text.trim());
    };
    let recent = recent.get(&source).map(Vec::as_slice).unwrap_or_default();
    if source == Source::Cluster {
        return clusters(app, recent, query);
    }
    let hits = lines(app, source, query, recent).into_iter();
    hits.filter_map(|line| match line {
        Line::Hit(hit) => row(source, hit),
        Line::Head(_) => None,
    })
    .collect()
}

fn sources(typed: &str) -> Vec<Row> {
    let named = Source::ALL
        .into_iter()
        .filter(|one| one.word().starts_with(typed));
    named
        .map(|one| Row {
            name: one.word().to_string(),
            detail: one.about().to_string(),
            then: Then::Fill(format!("{} ", one.word())),
        })
        .collect()
}

fn row(source: Source, hit: Hit) -> Option<Row> {
    let (name, detail, picked) = match source {
        Source::Files => (hit.label, hit.note, Picked::File(hit.key)),
        Source::Text => {
            let line = hit.line?;
            let name = format!("{}:{line}", hit.key);
            (name, hit.label, Picked::At(hit.key, line))
        }
        Source::Commits => (hit.label, hit.note, Picked::Commit(hit.key)),
        Source::Sessions => (
            hit.label,
            String::new(),
            Picked::Session(SessionId::new(hit.key)),
        ),
        Source::Worktrees => {
            let picked = Picked::Worktree(hit.session?, WorktreeId::new(&hit.key));
            (hit.label, hit.note, picked)
        }
        Source::Kinds => (hit.label, String::new(), Picked::Kind(hit.key)),
        Source::Cluster => return None,
    };
    let then = Then::Pick(picked);
    Some(Row { name, detail, then })
}

/// Every held `context/namespace` the query finds, then the contexts not held yet.
fn clusters(app: &AppState, recent: &[String], query: &str) -> Vec<Row> {
    let pairs = kube::namespace_lines(app, query, recent).into_iter();
    let mut rows: Vec<Row> = pairs.filter_map(namespace).collect();
    let known = kube::context_lines(app, query).into_iter();
    rows.extend(known.filter_map(|line| {
        let ScopeLine::Known(context) = &line else {
            return None;
        };
        let fill = format!("{} {context}/", Source::Cluster.word());
        Some(Row {
            name: context.clone(),
            detail: "attaches it".to_string(),
            then: Then::Both(Picked::Scope(line.clone(), How::Toggle), fill),
        })
    }));
    rows
}

fn namespace(line: ScopeLine) -> Option<Row> {
    let ScopeLine::Namespace(pair) = &line else {
        return None;
    };
    let (namespace, detail) = match pair.namespace.as_deref() {
        Some(one) => (one, ""),
        None => (WHOLE_MARK, WHOLE_NAME),
    };
    Some(Row {
        name: format!("{}/{namespace}", pair.context),
        detail: detail.to_string(),
        then: Then::Pick(Picked::Scope(line.clone(), How::Alone)),
    })
}

/// What the line's source reads to answer, with what that answer depends on.
pub fn asked(app: &AppState, text: &str) -> Option<((Source, String), Vec<Command>)> {
    let (source, query) = sought(text)?;
    let ask = |one| vec![Command::Workspace(one)];
    let (on, commands) = match source {
        Source::Files => (String::new(), ask(workspace::Command::ListPaths)),
        Source::Commits => (String::new(), ask(workspace::Command::ListCommits)),
        Source::Text if query.trim().is_empty() => (String::new(), Vec::new()),
        Source::Text => {
            let needle = query.trim().to_string();
            let search = workspace::Command::SearchText {
                needle: needle.clone(),
                only: Vec::new(),
            };
            (needle, ask(search))
        }
        _ => (String::new(), kube::asked(app, source)),
    };
    Some(((source, on), commands))
}
