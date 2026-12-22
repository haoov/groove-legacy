//! A pane's status line: the key mode while it has the keys, the modes, where the caret stands.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::grid::{Ground, badge, status, tab};

use super::{Mode, View, header};
use crate::ctx::Ctx;
use crate::editor::Editing;
use crate::grid::{Row, Span};
use crate::hit::Target;
use crate::{Focus, KeyMode, Ui};

/// The line at the foot of `room` for the pane showing `view`; `room` keeps what stands above.
pub(super) fn draw(
    ctx: &mut Ctx,
    room: &mut Rect,
    (app, ui, open): (&AppState, &Ui, &Open),
    view: View,
) {
    let on = ui.focus == Focus::Middle && view == ui.session.view;
    let mut row = Row::blank();
    if on {
        badged(&mut row, app, ui);
    }
    for (label, chosen, target) in tabs(app, ui, view) {
        row.spans
            .extend(tab(label.to_uppercase(), (chosen, target)));
    }
    if view.mode() == Mode::Change {
        row.end.push(header::worktree(open));
    }
    if let Some(caret) = caret(app, ui) {
        let role = if on { Role::Text } else { Role::Faint };
        row.end.extend([Span::gap(2), Span::named(caret, role)]);
    }
    status(ctx, room, row);
}

fn mode(app: &AppState, ui: &Ui) -> (&'static str, Role) {
    match ui.key_mode(app) {
        KeyMode::Normal => ("NORMAL", Role::Accent),
        KeyMode::Insert => ("INSERT", Role::Ok),
        KeyMode::Visual { rows: false } => ("VISUAL", Role::Merged),
        KeyMode::Visual { rows: true } => ("V-ROWS", Role::Merged),
        KeyMode::Resize => ("RESIZE", Role::Warn),
    }
}

/// Tints `row` in the key mode's colour.
pub(crate) fn tinted(row: &mut Row, app: &AppState, ui: &Ui) {
    row.ground = Ground::Tint(mode(app, ui).1);
}

/// Tints `row` and puts the key mode's badge first.
pub(crate) fn badged(row: &mut Row, app: &AppState, ui: &Ui) {
    let (word, role) = mode(app, ui);
    row.ground = Ground::Tint(role);
    let mut spans: Vec<Span> = badge(word, role).into();
    spans.push(Span::gap(1));
    spans.append(&mut row.spans);
    row.spans = spans;
}

/// A tab each mode the session brings; the pane's own mode followed by its views.
fn tabs(app: &AppState, ui: &Ui, view: View) -> Vec<(&'static str, bool, Target)> {
    let offered = View::offered(app);
    let mut tabs = Vec::new();
    for mode in Mode::ALL {
        if ui.session.brought(mode, &offered).is_none() {
            continue;
        }
        let here = mode == view.mode();
        tabs.push((mode.label(), here, Target::ModeTab(mode)));
        if !here {
            continue;
        }
        let views = mode.views().iter().filter(|one| offered.contains(one));
        let views: Vec<View> = views.copied().collect();
        if views.len() > 1 {
            let each = views
                .into_iter()
                .map(|one| (one.label(), one == view, Target::ViewTab(one)));
            tabs.extend(each);
        }
    }
    tabs
}

/// `line:column` of the caret in the buffer the pane draws, from one.
fn caret(app: &AppState, ui: &Ui) -> Option<String> {
    let editor = Editing::keyed(app, ui)?.editor(app)?;
    let caret = editor.buffer.caret();
    Some(format!("{}:{}", caret.line + 1, caret.column + 1))
}
