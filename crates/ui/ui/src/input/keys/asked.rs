//! The ask pane with the keys: enter approves what it asks, esc refuses it.

use groove_controllers::{AppState, Command, agent};

use super::super::{Key, Modifiers};
use crate::views::session::View;
use crate::views::session::review::waiting;
use crate::{Focus, Ui};

/// What `key` answers while the ask pane has the keys; `None` when it answers nothing.
pub(super) fn answered(
    (key, mods): (Key, Modifiers),
    ui: &Ui,
    app: &AppState,
) -> Option<Vec<Command>> {
    let held = ui.focus == Focus::Middle && ui.session.view == View::Ask;
    if !held || mods.ctrl || mods.alt || mods.shift {
        return None;
    }
    let id = waiting(app)?.id;
    let answer = match key {
        Key::Enter => agent::Command::Approve { id },
        Key::Escape => agent::Command::Refuse { id },
        _ => return None,
    };
    Some(vec![Command::Agent(answer)])
}

/// The ask refused when its pane goes; nothing for any other pane.
pub(super) fn closed(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let asked = ui.session.view == View::Ask;
    ui.session.close_pane();
    let gone = asked && !ui.session.shows(View::Ask);
    let refuse = waiting(app)
        .filter(|_| gone)
        .map(|one| agent::Command::Refuse { id: one.id });
    refuse.map(Command::Agent).into_iter().collect()
}
