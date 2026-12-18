//! The files the agent wrote back to back, as one block: each a link to its hunk in the diff.

use groove_types::chat::{Edit, Entry};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::grid::{GUTTER, Out};
use super::parts::{after, changes, cut_start, marked};
use super::rows::written;
use crate::hit::Target;
use crate::views::grid::{Row, Span};

/// `✎ edited 3 files` and what they gained and lost, then a row each file.
pub(super) fn rows<'a>(out: &mut Out<'a, '_>, edits: &'a [Entry]) {
    let mut row = marked(Span::icon(Mark::Edit, Role::Accent));
    let title = match written(edits).count() {
        1 => "edited 1 file".to_string(),
        many => format!("edited {many} files"),
    };
    row.push(Span::thin(title, Role::Muted));
    let sum = |(a, r): (u32, u32), one: &Edit| {
        let (plus, minus) = one.patch.map_or((0, 0), |p| (p.added, p.removed));
        (a + plus, r + minus)
    };
    row.end = changes(written(edits).fold((0, 0), sum));
    out.push(row);
    for edit in written(edits) {
        out.item(&edit.path);
        let row = file(out, edit);
        out.push(row);
    }
}

/// One file: its path in the accent, a link to its first hunk, its state and its `+/-`.
fn file<'a>(out: &Out<'a, '_>, edit: &'a Edit) -> Row<'a> {
    let mut end = Vec::new();
    match (edit.failed, edit.created) {
        (true, _) => end.extend([Span::thin("failed", Role::Bad), Span::gap(2)]),
        (_, true) => end.extend([Span::thin("new", Role::Ok), Span::gap(2)]),
        _ => {}
    }
    if let Some(patch) = edit.patch {
        end.extend(changes((patch.added, patch.removed)));
    }
    let wide: usize = end.iter().map(Span::width).sum();
    let room = out.seen.cols.saturating_sub(GUTTER + wide + 1);
    let within = super::within(out.seen.open, &edit.path);
    let shown = within.map_or_else(|| tail(&edit.path), |(_, rel)| rel);
    let mut row = after();
    row.push(Span::thin(cut_start(&shown, room), Role::Accent));
    row.end = end;
    row.target = Some(target(edit));
    row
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
