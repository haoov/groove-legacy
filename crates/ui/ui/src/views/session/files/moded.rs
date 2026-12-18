//! The Diff's sidebar: the whole change's totals on its head; its files are `changed`'s rows.

use groove_controllers::AppState;
use groove_controllers::workspace::Slot;
use groove_gfx::{Edges, Rect};
use groove_types::FileDiff;
use groove_ui_kit::widgets::{Heading, changes};

use crate::Ui;
use crate::ctx::Ctx;

pub(crate) mod browsed;
pub(crate) mod changed;
pub(crate) mod tree;

/// The head's words: `DIFF · 3 files`, the change's counts at the right.
pub fn head(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), row: Rect) {
    let files = super::changed(app, ui.session.slot());
    let added: u32 = files.iter().map(|one| one.added).sum();
    let deleted: u32 = files.iter().map(|one| one.deleted).sum();
    let mut inner = row.pad(Edges::across(ctx.tokens.md, 0.0));
    changes(ctx, &mut inner, (added, deleted), |ctx, role| {
        ctx.styles.small(role)
    });
    let said = match files.len() {
        1 => "1 file".to_string(),
        many => format!("{many} files"),
    };
    Heading::new("diff")
        .note(&said)
        .fold(true)
        .within(ctx, row, inner);
}

/// The focus the change needs: the file revealed, the chosen, the first; a change no worktree
/// lists, as a cluster write's, by its own order.
pub(crate) fn focused(app: &AppState, ui: &Ui, slot: Slot) -> Option<groove_controllers::Command> {
    let changes = &app.workspace.diff(slot).changes;
    let now = changes.focused();
    let files: Vec<&FileDiff> = super::changed(app, slot).iter().collect();
    let listed: Vec<&str> = match files.is_empty() {
        true => changes
            .files()
            .iter()
            .map(|one| one.path.as_str())
            .collect(),
        false => tree::order(&files, ui.session.flat)
            .into_iter()
            .map(|one| one.path.as_str())
            .collect(),
    };
    let held = |path: &&str| listed.contains(path);
    let revealed = ui.session.revealing.as_ref().map(|(path, _)| path.as_str());
    let kept = revealed.filter(held).or(now.filter(held));
    let path = kept.or_else(|| listed.first().copied());
    let lacks = path.is_none_or(|one| changes.get(one).is_none());
    if path == now || (path.is_some() && lacks) {
        return None;
    }
    let path = path.map(str::to_string);
    let focus = groove_controllers::workspace::Command::Focus { slot, path };
    Some(groove_controllers::Command::Workspace(focus))
}

/// The Diff with the keys edits the file it focuses, opened at its first change.
pub(crate) fn keyed(app: &AppState, ui: &Ui) -> Option<groove_controllers::Command> {
    use groove_controllers::workspace::Command;
    use groove_types::{Caret, RowKind, Selection};
    let keys = ui.focus == crate::Focus::Middle && diffing(ui);
    let keys = keys && ui.session.slot() == Slot::Worktree;
    let path = app.workspace.own.changes.focused().filter(|_| keys)?;
    let open = app.workspace.active().is_some_and(|one| one.path == path);
    let opening = format!("opening {path}");
    if open || app.pending.iter().any(|one| one.label == opening) {
        return None;
    }
    let revealed = ui.session.revealing.as_ref().filter(|(one, _)| one == path);
    let at = match (revealed, app.workspace.buffer(path)) {
        (Some((_, line)), _) => Some(Selection::at(Caret::new(*line as usize, 0))),
        (None, Some(_)) => None,
        (None, None) => {
            let rows: Vec<groove_types::Row> =
                app.workspace.own.changes.get(path)?.rows().collect();
            let changed = rows
                .iter()
                .position(|row| matches!(row.kind, RowKind::Added | RowKind::Removed));
            let (earlier, from) = rows.split_at(changed.unwrap_or(0));
            let line = from.iter().find_map(|row| row.new);
            let line = line.or_else(|| earlier.iter().rev().find_map(|row| row.new));
            Some(Selection::at(Caret::new(line.unwrap_or(0) as usize, 0)))
        }
    };
    let path = path.to_string();
    Some(groove_controllers::Command::Workspace(Command::OpenFile {
        path,
        at,
    }))
}

/// Whether the middle is the Diff.
pub(crate) fn diffing(ui: &Ui) -> bool {
    ui.session.view == crate::views::session::View::Diff
}

/// Whether the middle is an Application's drift, read for the tab shown.
pub(crate) fn drifting(app: &AppState, ui: &Ui) -> bool {
    let Some(tab) = ui.session.resources.tab() else {
        return false;
    };
    let key = tab.link.pod();
    let read = app.workspace.drift().is_some_and(|(one, _)| *one == key);
    kubing(ui) && ui.session.shows_drift() && read
}

/// Whether the pane with the keys lists a change: the Diff's, a drift's, or the ask's.
pub(crate) fn changing(app: &AppState, ui: &Ui) -> bool {
    use crate::views::session::View;
    let shown = matches!(ui.session.view, View::Diff | View::Ask);
    shown || drifting(app, ui)
}

/// Whether the middle is the Kubernetes mode.
pub(crate) fn kubing(ui: &Ui) -> bool {
    ui.session.view == crate::views::session::View::KUBERNETES
}

/// Whether the middle is the Diff or Files, the code surface.
pub(crate) fn coding(ui: &Ui) -> bool {
    use crate::views::session::View;
    matches!(ui.session.view, View::Diff | View::Files) || ui.session.view == View::Job
}
