//! VISUAL: `v` and `V` enter it, the same key again goes back to NORMAL, esc too and drops the selection.

use groove_controllers::AppState;

use super::super::{Key, Modifiers};
use crate::{KeyMode, Ui};

/// Esc in VISUAL: NORMAL again, the selection for the caller to drop.
pub(super) fn left((key, mods): (Key, Modifiers), ui: &mut Ui, app: &AppState) -> bool {
    let esc = key == Key::Escape && !mods.ctrl && !mods.shift;
    let left = esc && ui.key_mode(app).visual().is_some();
    if left {
        ui.switch_mode(app, KeyMode::Normal);
    }
    left
}

/// VISUAL by rows or by cells; NORMAL from the same VISUAL.
pub(super) fn toggled(rows: bool, ui: &mut Ui, app: &AppState) {
    let mode = match ui.key_mode(app).visual() {
        Some(now) if now == rows => KeyMode::Normal,
        _ => KeyMode::Visual { rows },
    };
    ui.switch_mode(app, mode);
}
