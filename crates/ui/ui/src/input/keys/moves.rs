//! Keys that move rather than type: `ctrl+j` and `ctrl+k` down and up a list, a pane resized.

use super::super::{Key, Modifiers};
use crate::keymap::{Action, Keymap};
use crate::views::session::agent_pane::{Band, offered};
use crate::{Focus, Ui};
use groove_controllers::AppState;

/// The key as an arrow when a list has the keys and the key is bound to a step down or up it.
pub(super) fn arrowed(
    (key, mods): (Key, Modifiers),
    (ui, app): (&Ui, &AppState),
    keymap: &Keymap,
) -> (Key, Modifiers) {
    let step = [(Action::ListDown, Key::Down), (Action::ListUp, Key::Up)]
        .into_iter()
        .find(|(action, _)| keymap.is(*action, key, mods));
    match step {
        Some((_, arrow)) if listing(ui) || banded(ui, app) => (arrow, Modifiers::default()),
        _ => (key, mods),
    }
}

/// A scope panel, the rail, the sidebar, the board or the Kubernetes list.
fn listing(ui: &Ui) -> bool {
    if ui.settings.open || ui.overlay.is_some() {
        return false;
    }
    if ui.board.open {
        return true;
    }
    match ui.focus {
        Focus::Rail | Focus::Sidebar => true,
        Focus::Workspace => ui.session.view.kube() && ui.session.resources.tab().is_none(),
        Focus::Agent | Focus::Terminal => false,
    }
}

/// The rows the band at the command line's foot lists, while it has the keys.
fn banded(ui: &Ui, app: &AppState) -> bool {
    if !ui.prompting() || ui.focus != Focus::Agent {
        return false;
    }
    match ui.agent.band {
        Band::Command | Band::Find => true,
        Band::Agent => !offered::offered(app, ui).is_empty(),
    }
}

/// What a resize chord asks: across or up and down, and whether the boundary goes right or down.
pub(super) fn nudge(action: Action) -> Option<(bool, bool)> {
    match action {
        Action::ResizeLeft => Some((true, false)),
        Action::ResizeRight => Some((true, true)),
        Action::ResizeUp => Some((false, false)),
        Action::ResizeDown => Some((false, true)),
        _ => None,
    }
}
