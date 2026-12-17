//! The terminal selection copied with the keys.

use groove_controllers::{AppState, Command};

use crate::{Focus, Grid};

/// The terminal's selection, to the clipboard, while it has the keys.
pub(super) fn copied(focus: Focus, app: &AppState) -> Vec<Command> {
    let grid = match focus {
        Focus::Drawer => app
            .session
            .selected
            .as_ref()
            .and_then(|session| app.shell.held(session))
            .map(Grid::Shell),
        _ => None,
    };
    grid.map_or_else(Vec::new, |grid| crate::input::selection::copied(app, grid))
}
