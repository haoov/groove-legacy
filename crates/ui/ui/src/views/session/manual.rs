//! The drawer: the terminal's grid, the agent's line, the status line at its foot.

mod grid;
mod status;
mod told;

pub(crate) use grid::{foot_band, rows_tall, rows_used};
pub(crate) use told::told_row;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_controllers::shell_service::Shell;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Depth, Pane};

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
    let focused = ui.focus == crate::Focus::Drawer;
    let paned = Pane::new().depth(Depth::Floating).edged(focused);
    let mut body = paned.draw(ctx, rect).room;
    status::draw(ctx, &mut body, (app, ui, open));
    let Some(shell) = app.shell.shell(&open.session.id) else {
        if !ui.prompting() {
            said(ctx, body, "no terminal yet");
        }
        return;
    };
    let pane = ctx.app.layout.shell_pane(&ctx.tokens);
    let seen = (ui.on_terminal(), ui.prompting());
    grid(ctx, (pane, app), shell, seen);
}

/// The terminal's grid, or what stands in its place.
fn grid(ctx: &mut Ctx, (pane, app): (Rect, &AppState), shell: &Shell, seen: (bool, bool)) {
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
}

fn said(ctx: &mut Ctx, pane: Rect, text: &str) {
    let room = pane.pad(Edges::all(ctx.tokens.md));
    let [line, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, line);
}
