//! A pane's status line: the key mode while it has the keys, the modes, where the caret stands.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Badge, Tab, status_line, status_tabs};

use super::{Mode, View, header};
use crate::ctx::Ctx;
use crate::editor::Editing;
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
    let line = status_line(ctx, room);
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut line = line.pad(Edges::across(sm, md));
    if on {
        chip(ctx, &mut line, app, ui);
    }
    status_tabs(ctx, &mut line, tabs(app, ui, view), false);
    if let Some(caret) = caret(app, ui) {
        let style = ctx.styles.log(if on { Role::Text } else { Role::Faint });
        Label::new(&caret, style).right(ctx, &mut line, md);
    }
    if view.mode() == Mode::Change {
        let wide = header::worktree_wide(ctx, open);
        if wide <= line.w {
            let [_, chip] = row_in(line, [Spec::fill(), Spec::wide(wide)]);
            header::worktree_of(ctx, chip, open);
        }
    }
}

/// The key mode on a badge at the left of `line`.
pub(super) fn chip(ctx: &mut Ctx, line: &mut Rect, app: &AppState, ui: &Ui) {
    let (word, role) = match ui.key_mode(app) {
        KeyMode::Normal => ("NORMAL", Role::Accent),
        KeyMode::Insert => ("INSERT", Role::Ok),
    };
    Badge::new(word, role).left(ctx, line, ctx.tokens.md);
}

/// A tab each mode the session brings; the pane's own mode followed by its views.
fn tabs(app: &AppState, ui: &Ui, view: View) -> Vec<Tab<'static, Target>> {
    let offered = View::offered(app);
    let mut tabs = Vec::new();
    for mode in Mode::ALL {
        if ui.session.brought(mode, &offered).is_none() {
            continue;
        }
        let here = mode == view.mode();
        tabs.push(Tab::new(mode.label(), Target::ModeTab(mode), here));
        if !here {
            continue;
        }
        let views = mode.views().iter().filter(|one| offered.contains(one));
        let views: Vec<View> = views.copied().collect();
        if views.len() > 1 {
            let each = views
                .into_iter()
                .map(|one| Tab::new(one.label(), Target::ViewTab(one), one == view));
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
