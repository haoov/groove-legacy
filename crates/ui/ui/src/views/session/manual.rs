//! The drawer: the terminal as a pane of the grid, the agent's line, the status line at its foot.

mod fit;
mod lines;
mod pane;
mod status;
mod told;

pub(crate) use fit::{foot_band, rows_tall, rows_used};
pub(crate) use pane::TerminalPane;
pub(crate) use told::told;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::{Counted, Place, drawn, scrolled};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Depth, Pane};

/// Where the terminal's rows stand, and what the pointer does to them between events.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GridsUi {
    pub place: Place,
    pub counted: Counted,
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
    ctx.hit(pane, Target::Shell(shell.id));
    let Some((grid, sight)) = drawn::<TerminalPane>(ctx, app, ui, pane) else {
        return;
    };
    let scroll = scrolled::<TerminalPane>(sight, ui.session.grids.place.scroll);
    let room = ctx.app.hits.terminal().room;
    let top = room.y + sight.y(0, scroll);
    let lifted = grid.blocks.banded().map(|from| (from, sight.line));
    let origin = (room.x, top + lifted.map_or(0.0, |(_, line)| line));
    ctx.app.hits.grid_at(shell.id, origin, lifted);
}

fn said(ctx: &mut Ctx, pane: Rect, text: &str) {
    let room = pane.pad(Edges::all(ctx.tokens.md));
    let [line, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, line);
}
