//! The files the agent wrote back to back, as one block: each a link to its hunk in the diff.

use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::chat::{Edit, Entry};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{changes, glass_hoverable};

use super::grid::GUTTER;
use super::parts::{after, gutter};
use super::rows::written;
use crate::ctx::Ctx;
use crate::hit::Target;

/// `✎ edited 3 files` and what they gained and lost.
pub(super) fn head(ctx: &mut Ctx, line: Rect, edits: &[Entry]) {
    let mut top = gutter(ctx, line, "✎", Role::Accent);
    let title = match written(edits).count() {
        1 => "edited 1 file".to_string(),
        many => format!("edited {many} files"),
    };
    let sum = |(a, r): (u32, u32), one: &Edit| {
        let (plus, minus) = one.patch.map_or((0, 0), |p| (p.added, p.removed));
        (a + plus, r + minus)
    };
    let total = written(edits).fold((0, 0), sum);
    changes(ctx, &mut top, total, |ctx, role| ctx.styles.body(role));
    Label::new(&title, ctx.styles.body(Role::Muted)).draw(ctx, top);
}

/// One file: its path in the accent, a link to its first hunk, and its `+/−`.
pub(super) fn file(ctx: &mut Ctx, open: &Open, line: Rect, edit: &Edit) {
    glass_hoverable(ctx, line, target(edit));
    let mut room = after(ctx, line, GUTTER);
    if let Some(patch) = edit.patch {
        let counts = (patch.added, patch.removed);
        changes(ctx, &mut room, counts, |ctx, role| ctx.styles.body(role));
    }
    let state = match (edit.failed, edit.created) {
        (true, _) => Some(("failed", Role::Bad)),
        (_, true) => Some(("new", Role::Ok)),
        _ => None,
    };
    if let Some((word, role)) = state {
        Label::new(word, ctx.styles.body(role)).right(ctx, &mut room, ctx.tokens.sm);
    }
    let shown = super::within(open, &edit.path).map_or_else(|| tail(&edit.path), |(_, rel)| rel);
    Label::new(&shown, ctx.styles.body(Role::Accent))
        .cut_start()
        .draw(ctx, room);
}

/// What a click or enter on the file opens: its first hunk.
pub(crate) fn target(edit: &Edit) -> Target {
    Target::Edited {
        path: edit.path.clone(),
        line: edit.patch.map_or(1, |one| one.line),
    }
}

/// A path outside the session's worktrees, by its last two parts.
fn tail(path: &str) -> String {
    let parts: Vec<&str> = path.rsplit('/').take(2).collect();
    parts.into_iter().rev().collect::<Vec<_>>().join("/")
}
