//! The row Groove draws over a terminal's prompt: its folder, branch, cluster and last run.

use std::path::Path;

use groove_controllers::AppState;
use groove_controllers::shell_service::Shell;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::{Label, lasted};

use crate::ctx::Ctx;

/// The terminal's folder, branch, cluster and last run across `line`.
pub(crate) fn told_row(ctx: &mut Ctx, line: Rect, shell: &Shell, app: &AppState) {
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
    if let Some((exit, took)) = told.last {
        said.push(last(exit, took));
    }
    let mut room = line;
    for (text, role) in &said {
        let label = Label::new(text, ctx.styles.shell(*role, ctx.tokens.text));
        label.left(ctx, &mut room, ctx.tokens.lg);
    }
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

/// `✓ 0.4s` for a run that passed, `✗ 101 · 9s` for one that failed.
fn last(exit: Option<i32>, took: std::time::Duration) -> (String, Role) {
    match exit {
        Some(0) | None => (format!("✓ {}", lasted(took)), Role::Ok),
        Some(code) => (format!("✗ {code} · {}", lasted(took)), Role::Bad),
    }
}
