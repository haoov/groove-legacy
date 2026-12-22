//! What a click on the drawer's terminal does.

use groove_controllers::{AppState, Command};

use crate::hit::{Hits, Target};
use crate::input::selection::{pressed as pressed_on, shell_cell};
use crate::layout::{Layout, grid_in};
use crate::{Focus, Grid, Ui};
use groove_ui_kit::base::ctx::Metrics;

pub(super) fn acted(
    target: &Target,
    point: (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let Target::Shell(id) = target else {
        return None;
    };
    Some(pressed(ui, app, *id, point, (hits, metrics)))
}

/// A press on a terminal: the keys go to it, and a selection begins where it landed.
fn pressed(
    ui: &mut Ui,
    app: &AppState,
    id: u64,
    point: (f32, f32),
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    if app.session.selected.is_none() {
        return Vec::new();
    }
    ui.focus = Focus::Drawer;
    ui.set_input(None);
    let Some(cell) = shell_cell(id, point, hits, metrics) else {
        return Vec::new();
    };
    pressed_on(ui, app, Grid::Shell(id), cell)
}

/// The grid the terminal holds in the drawer.
pub(super) fn sized(ui: &Ui, metrics: Metrics) -> (u16, u16) {
    let (layout, tokens) = (Layout::full(metrics, ui), metrics.tokens());
    grid_in(layout.shell_pane(&tokens), &tokens, metrics.cell)
}
