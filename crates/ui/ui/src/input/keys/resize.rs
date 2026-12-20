//! RESIZE: hjkl or the arrows move the boundary of the pane that has the keys.

use groove_controllers::Command;
use groove_controllers::config::Command as Config;
use groove_ui_kit::base::ctx::Metrics;

use super::moves;
use crate::Ui;
use crate::input::Key;
use crate::keymap::Action;

/// A key in RESIZE: a direction moves the boundary, esc or enter leaves, any other is dropped.
pub(super) fn keyed(key: Key, ui: &mut Ui, seen: Metrics) -> Vec<Command> {
    let action = match key {
        Key::Char('h') | Key::Left => Action::ResizeLeft,
        Key::Char('j') | Key::Down => Action::ResizeDown,
        Key::Char('k') | Key::Up => Action::ResizeUp,
        Key::Char('l') | Key::Right => Action::ResizeRight,
        Key::Escape | Key::Enter => {
            ui.resizing = false;
            return Vec::new();
        }
        _ => return Vec::new(),
    };
    moves::nudge(action).map_or_else(Vec::new, |nudge| nudged(nudge, ui, seen))
}

/// The boundary moved one step, the split kept in the config.
pub(super) fn nudged(nudge: (bool, bool), ui: &mut Ui, seen: Metrics) -> Vec<Command> {
    if ui.focus.in_middle() && ui.session.nudge(nudge) {
        return Vec::new();
    }
    crate::input::pointer::nudged(ui, nudge, seen);
    vec![Command::Config(Config::KeepPanes(ui.split.panes()))]
}
