//! The Diff's sidebar: the whole change's totals on its head, then the changed files as a tree or flat.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::FileDiff;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Heading, changes, folder, glass_hoverable};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

pub(crate) mod browsed;
pub(crate) mod tree;

use tree::{Kind, Line};

/// The head's words: `DIFF · 3 files`, the change's counts at the right.
pub fn head(ctx: &mut Ctx, app: &AppState, row: Rect, shown: bool) {
    let files = super::changed(app);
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
        .fold(shown)
        .within(ctx, row, inner);
}

/// The changed files; returns their room and how far they scroll.
pub fn body(ctx: &mut Ctx, app: &AppState, ui: &Ui, room: Rect) -> (Rect, f32) {
    (room, listed(ctx, room, app, ui))
}

/// The changed files, a right click on them switching tree and list; returns how far they scroll.
fn listed(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) -> f32 {
    let files: Vec<&FileDiff> = super::changed(app).iter().collect();
    ctx.hit(body, Target::Listing);
    if files.is_empty() {
        let line = groove_ui_kit::shape::band(body, 0.0, ctx.tokens.row);
        let line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        Label::new("nothing changed", ctx.styles.small(Role::Faint)).draw(ctx, line);
        return 0.0;
    }
    let lines = tree::lines(&files, ui.session.flat, &ui.session.closed);
    let at = (Scroller::Files, ui.offset(Scroller::Files));
    let height = ctx.tokens.row;
    crate::offsets::listed(
        ctx,
        body,
        at,
        &lines,
        |_| height,
        |ctx, line, one| drawn(ctx, line, app, one),
    )
}

fn drawn(ctx: &mut Ctx, line: Rect, app: &AppState, one: &Line) {
    let indent = ctx.tokens.md + ctx.tokens.md * one.depth as f32;
    let mut room = line.pad(Edges::across(indent, ctx.tokens.md));
    match &one.kind {
        Kind::Dir(open, count) => {
            glass_hoverable(ctx, line, Target::Group(one.path.clone()));
            folder(ctx, &mut room, *open, Role::Faint);
            if !open {
                let said = match count {
                    1 => "1 file".to_string(),
                    many => format!("{many} files"),
                };
                Label::new(&said, ctx.styles.small(Role::Faint)).right(ctx, &mut room, 0.0);
            }
            Label::new(&one.name, ctx.styles.body(Role::Muted)).draw(ctx, room);
        }
        Kind::File(file, dir) => {
            let shown = app.workspace.changes.focused() == Some(file.path.as_str());
            if shown {
                groove_ui_kit::widgets::glass_chosen(ctx, line);
            }
            glass_hoverable(ctx, line, Target::File(file.path.clone()));
            let read = crate::views::session::diff::is_read(app, &file.path);
            file_row(ctx, room, (file, &one.name, dir.as_deref()), read);
        }
    }
}

/// A file's name and its folder from the left; its counts and its git letter at the right.
fn file_row(ctx: &mut Ctx, mut room: Rect, (file, name, dir): Named, read: bool) {
    let dim = |role: Role| if read { Role::Ghost } else { role };
    let letter = file.status.letter().to_string();
    let style = ctx.styles.small(dim(super::rows::status_role(file.status)));
    Label::new(&letter, style).right(ctx, &mut room, 0.0);
    changes(ctx, &mut room, (file.added, file.deleted), |ctx, role| {
        ctx.styles.small(dim(role))
    });
    let style = ctx.styles.body(dim(Role::Text));
    Label::new(name, style).left(ctx, &mut room, ctx.tokens.sm);
    if let Some(dir) = dir {
        Label::new(dir, ctx.styles.small(Role::Ghost)).draw(ctx, room);
    }
}

/// A changed file, the name its row reads as, and its folder in the flat list.
type Named<'a> = (&'a FileDiff, &'a str, Option<&'a str>);

/// The focus the change needs: the file revealed, the chosen, the first; a change no worktree
/// lists, as a cluster write's, by its own order.
pub(crate) fn focused(app: &AppState, ui: &Ui) -> Option<groove_controllers::Command> {
    let changes = &app.workspace.changes;
    let now = changes.focused();
    let files: Vec<&FileDiff> = super::changed(app).iter().collect();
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
    let focus = groove_controllers::workspace::Command::Focus { path };
    Some(groove_controllers::Command::Workspace(focus))
}

/// The Diff with the keys edits the file it focuses, opened at its first change.
pub(crate) fn keyed(app: &AppState, ui: &Ui) -> Option<groove_controllers::Command> {
    use groove_controllers::workspace::Command;
    use groove_types::{Caret, RowKind, Selection};
    let keys = ui.focus == crate::Focus::Middle && diffing(ui);
    let path = app.workspace.changes.focused().filter(|_| keys)?;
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
            let rows: Vec<groove_types::Row> = app.workspace.changes.get(path)?.rows().collect();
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

/// What the sidebar's list scrolls: the kinds on the Kubernetes mode, else the files.
pub(crate) fn listed_by(app: &AppState, ui: &Ui) -> Scroller {
    match kubing(ui) && !drifting(app, ui) {
        true => Scroller::Kinds,
        false => Scroller::Files,
    }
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
