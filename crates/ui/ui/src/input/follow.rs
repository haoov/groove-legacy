//! The file view and the diff keep the caret in sight once a key has moved it.

use groove_controllers::AppState;
use groove_controllers::workspace_service::display_of;
use groove_types::Caret;

use crate::components::cells::Wrap;
use crate::hit::Hits;
use crate::views::session::diff::text_at;
use crate::views::session::{Face, View};
use crate::{Focus, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// Scrolls to a caret that moved since the last call, on both axes.
pub fn follow(ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    let Some(caret) = caret_of(ui, app) else {
        return;
    };
    if ui.session.followed.replace(caret) == Some(caret) {
        return;
    }
    let Some(rect) = hits.code_rect(ui.session.surface()) else {
        return;
    };
    let line = metrics.tokens().line;
    let Some(row) = row_of(ui, app, caret) else {
        return;
    };
    *ui.session.scroll_mut() = into_view(ui.session.scroll(), row * line, line, rect.h);
    sideways(ui, app, (hits, metrics), caret);
}

/// Centres the view once on the definition just landed on, in the file tab when the diff lacks it.
pub fn land(ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    super::drift::landed(ui, app, metrics);
    let servers = &app.workspace.servers;
    let Some((path, at)) = servers.landed.as_ref() else {
        return;
    };
    let active = app.workspace.active();
    let here = active.is_some_and(|one| one.path == *path && one.new.caret() == *at);
    if !here || ui.session.centred == servers.landings {
        return;
    }
    if ui.session.view == View::Diff {
        let changes = &app.workspace.own.changes;
        if changes.get(path).is_none() {
            ui.session.pick(View::Files);
        } else if changes.focused() != Some(path.as_str()) {
            ui.session.revealing = Some((path.clone(), at.line as u32));
            return;
        }
    }
    let (Some(rect), Some(row)) = (hits.code_rect(ui.session.surface()), row_of(ui, app, *at))
    else {
        return;
    };
    let line = metrics.tokens().line;
    *ui.session.scroll_mut() = (row * line - (rect.h - line) / 2.0).max(0.0);
    sideways(ui, app, (hits, metrics), *at);
    (ui.session.centred, ui.session.followed) = (servers.landings, Some(*at));
}

/// The surface's row the caret stands on.
pub(super) fn row_of(ui: &Ui, app: &AppState, caret: Caret) -> Option<f32> {
    let face = ui.session.face();
    let line = match face {
        Face::File => Some(caret.line),
        Face::Stream(_) => crate::views::session::diff::edited(app, ui).and_then(|one| {
            app.workspace
                .own
                .changes
                .row_of(&one.path, caret.line as u32)
        }),
    };
    let code = match crate::views::session::diff::wrapping::wrap_of(app, ui) {
        Some((starts, cols)) => {
            let (display, wrap) = caret_display(app, ui, caret, cols);
            line.map(|line| {
                crate::views::session::diff::wrapping::row_of(&starts, &wrap, (line, display))
            })
        }
        None => line,
    };
    Some(code? as f32)
}

/// Scrolls the surface so its row `row` stands in sight.
pub(super) fn shown_row(ui: &mut Ui, (hits, metrics): (&Hits, Metrics), row: usize) {
    let Some(rect) = hits.code_rect(ui.session.surface()) else {
        return;
    };
    let line = metrics.tokens().line;
    *ui.session.scroll_mut() = into_view(ui.session.scroll(), row as f32 * line, line, rect.h);
}

/// Scrolls the surface so its row `row` stands at `part` of its room: 0 the top, 1 the foot.
pub(super) fn placed_row(ui: &mut Ui, (hits, metrics): (&Hits, Metrics), row: usize, part: f32) {
    let Some(rect) = hits.code_rect(ui.session.surface()) else {
        return;
    };
    let line = metrics.tokens().line;
    *ui.session.scroll_mut() = (row as f32 * line - part * (rect.h - line)).max(0.0);
}

/// The surface's row at `part` of the rows in sight: 0 the first, 1 the last.
pub(super) fn sighted(ui: &Ui, (hits, metrics): (&Hits, Metrics), part: f32) -> Option<usize> {
    let rect = hits.code_rect(ui.session.surface())?;
    let (line, scroll) = (metrics.tokens().line, ui.session.scroll());
    let first = (scroll / line).ceil();
    let last = ((scroll + rect.h) / line).floor() - 1.0;
    Some((first + part * (last - first).max(0.0)).round().max(0.0) as usize)
}

/// The sideways offset that keeps `caret` in sight; none while lines wrap.
fn sideways(ui: &mut Ui, app: &AppState, (hits, metrics): (&Hits, Metrics), caret: Caret) {
    let wrapped = crate::views::session::diff::wrapping::wrap_of(app, ui);
    if wrapped.is_some() {
        *ui.session.across_mut() = 0.0;
    } else if let Some(editor) = crate::views::session::diff::edited(app, ui) {
        let to = across_at(ui, app, (&editor.path, caret), (hits, metrics));
        *ui.session.across_mut() = to;
    }
}

/// The caret's display column on its line of the file being edited, and that line's rows.
fn caret_display(app: &AppState, ui: &Ui, caret: Caret, cols: usize) -> (usize, Wrap) {
    let editor = crate::views::session::diff::edited(app, ui);
    let read = editor.and_then(|one| text_at((app, ui), &one.path, caret.line));
    let (text, width) = read.unwrap_or_default();
    (
        display_of(&text, caret.column, width),
        Wrap::of(&text, width, cols),
    )
}

/// The least change to the sideways offset that shows `at` of the file at `path`.
pub(crate) fn across_at(
    ui: &Ui,
    app: &AppState,
    (path, at): (&str, Caret),
    (hits, metrics): (&Hits, Metrics),
) -> f32 {
    let across = ui.session.across();
    match text_at((app, ui), path, at.line) {
        Some((text, width)) => across_to(
            across,
            display_of(&text, at.column, width),
            (ui.session.surface(), hits),
            metrics,
        ),
        None => across,
    }
}

/// The least change to `across` that shows display column `column` of the rows drawn at `rows`.
fn across_to(
    across: f32,
    column: usize,
    (surface, hits): (crate::views::session::Surface, &Hits),
    metrics: Metrics,
) -> f32 {
    let Some(rect) = hits.code_rect(surface) else {
        return across;
    };
    let chars = hits.chars(surface);
    let room = rect.right() - (chars.left + across) - metrics.tokens().md;
    into_view(across, column as f32 * chars.advance, chars.advance, room)
}

/// The caret of the file being edited, while the code holds the keyboard.
fn caret_of(ui: &Ui, app: &AppState) -> Option<Caret> {
    let here = ui.focus == Focus::Middle && !ui.session.typing();
    let editor = crate::views::session::diff::edited(app, ui).filter(|_| here)?;
    Some(editor.buffer.caret())
}

/// The least offset change that shows `[at, at + size)` in a window of `room`.
fn into_view(offset: f32, at: f32, size: f32, room: f32) -> f32 {
    if at < offset {
        return at;
    }
    if at + size > offset + room {
        return (at + size - room).max(0.0);
    }
    offset
}
