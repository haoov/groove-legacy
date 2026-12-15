//! The command line: the status line, the terminals' grids, the agent's line at its foot.

mod grid;
mod head;
mod list;
mod told;

pub(crate) use grid::{foot_band, rows_tall, rows_used};
pub(crate) use list::list_tall;
pub(crate) use told::told_row;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_controllers::shell_service::Shell;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Depth, Pane};

/// What the pointer does to a terminal's grid between events.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GridsUi {
    /// Wheel pixels not yet worth a line.
    pub carried: f32,
    /// Shift was held: the selection is ours even where the program reads the mouse.
    pub bypassed: bool,
}

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open) {
    let rect = ctx.app.layout.manual;
    if rect.is_empty() {
        return;
    }
    let paned = Pane::new()
        .depth(Depth::Floating)
        .headed(true)
        .draw(ctx, rect);
    let (line, body) = (paned.head.unwrap_or_default(), paned.room);
    head::draw(ctx, line, (app, ui, open));
    let shells = app.shell.shells(&open.session.id);
    let Some(shells) = shells.filter(|one| !one.tabs.is_empty()) else {
        if !ui.prompting() {
            said(
                ctx,
                body,
                "no terminal yet: + opens one in the session's directory",
            );
        }
        return;
    };
    let listed = ctx.app.layout.list > 0.0;
    if listed {
        list::draw(ctx, body, shells);
    }
    let shown = shells.shown();
    let panes = ctx
        .app
        .layout
        .shell_panes(&ctx.tokens, (shown.len(), listed));
    let typing = ui.focus == crate::Focus::Terminal;
    for (shell, pane) in shown.iter().zip(panes) {
        let up = shells.focused() == Some(shell.id);
        let seen = (typing && up, ui.prompting() && up);
        grid(ctx, (pane, app), shell, (seen, shown.len() > 1));
    }
}

/// One terminal's grid, or what stands in its place; a pane of several can close alone. `seen`:
/// whether it has the keys, whether the agent's line stands for its prompt.
fn grid(
    ctx: &mut Ctx,
    (pane, app): (Rect, &AppState),
    shell: &Shell,
    (seen, closable): ((bool, bool), bool),
) {
    ctx.hit(pane, Target::Shell(shell.id));
    match (&shell.terminal, &shell.failed) {
        (Some(terminal), _) => grid::anchored(ctx, (pane, shell, app), terminal, seen),
        (None, Some(why)) => said(ctx, pane, why),
        (None, None) => said(ctx, pane, "starting the shell…"),
    }
    if let Some(code) = shell.exited {
        let [_, line] = column_in(pane, [Spec::fill(), Spec::tall(ctx.tokens.row)]);
        let room = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        let words = format!("exited {code}");
        Label::new(&words, ctx.styles.small(Role::Faint)).draw(ctx, room);
    }
    if closable {
        let [top, _] = column_in(pane, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        let mut room = top.pad(Edges::across(0.0, ctx.tokens.xs));
        ctx.layer();
        let close = Button::icon(Mark::Close, 0, Target::ShellClose(shell.id), Role::Faint);
        close.right(ctx, &mut room, 0.0);
    }
}

fn said(ctx: &mut Ctx, pane: Rect, text: &str) {
    let room = pane.pad(Edges::all(ctx.tokens.md));
    let [line, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, line);
}
