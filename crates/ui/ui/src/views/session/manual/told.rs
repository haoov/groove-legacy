//! The row Groove lays over a terminal's prompt: its folder, branch, cluster and last run.

use std::path::Path;

use groove_controllers::AppState;
use groove_controllers::shell_service::Shell;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::lasted;

use crate::views::grid::{Row, Span};

/// Cells between two of the row's words.
const GAP: usize = 2;

/// The terminal's folder, branch, cluster and last run.
pub(crate) fn told(shell: &Shell, app: &AppState) -> Row<'static> {
    let told = shell
        .terminal
        .as_ref()
        .map(|one| one.told())
        .unwrap_or_default();
    let mut said = Vec::new();
    if let Some(cwd) = told.cwd.as_deref() {
        said.push((folder(Path::new(cwd), &app.env.home), Role::Accent));
    }
    if let Some(branch) = told.branch.filter(|one| !one.is_empty()) {
        said.push((branch, Role::Merged));
    }
    if let Some(cluster) = shell.context.clone() {
        let role = hue(app, &cluster);
        said.push((cluster, role));
    }
    let mut row = Row::blank();
    for (at, (text, role)) in said.into_iter().enumerate() {
        if at > 0 {
            row.push(Span::gap(GAP));
        }
        row.push(Span::thin(text, role));
    }
    if let Some((exit, took)) = told.last {
        let (mark, text, role) = last(exit, took);
        row.to(row.width() + GAP).push(Span::icon(mark, role));
        row.push(Span::thin(format!(" {text}"), role));
    }
    row
}

/// The cluster in the hue Settings gave its context.
fn hue(app: &AppState, cluster: &str) -> Role {
    let context = cluster.split('/').next().unwrap_or(cluster);
    app.config
        .cluster(context)
        .map_or(Role::Muted, |one| Role::Hue(one.hue))
}

/// `~` for the home folder, else the folder's last name.
fn folder(path: &Path, home: &Path) -> String {
    match (path == home, path.file_name()) {
        (true, _) => "~".to_string(),
        (false, Some(name)) => name.to_string_lossy().into_owned(),
        (false, None) => path.display().to_string(),
    }
}

/// A check and `0.4s` for a run that passed, a cross and `101 · 9s` for one that failed.
fn last(exit: Option<i32>, took: std::time::Duration) -> (Mark, String, Role) {
    match exit {
        Some(0) | None => (Mark::Met, lasted(took), Role::Ok),
        Some(code) => (Mark::Unmet, format!("{code} · {}", lasted(took)), Role::Bad),
    }
}
