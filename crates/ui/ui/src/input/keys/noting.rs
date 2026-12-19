//! The note being typed in the surface: what it leaves, and what drops it.

use groove_controllers::Command;
use groove_types::Edit;

use super::super::{Key, Modifiers};
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::keymap::Keymap;

/// One keystroke while a note is being typed.
pub(super) fn in_note(key: Key, mods: Modifiers, ui: &mut Ui, keymap: &Keymap) -> Vec<Command> {
    let Some(noting) = ui.session.noting.as_mut() else {
        return Vec::new();
    };
    match key {
        Key::Escape if escaped(&mut noting.input) => {}
        Key::Escape => *ui.session.noting = None,
        Key::Enter if mods.shift => {
            noting.input.edit(&Edit::Newline);
        }
        Key::Enter => return sent(ui),
        key => return typing((key, mods), &mut noting.input, keymap).sent,
    }
    Vec::new()
}

/// The note being typed, sent where its words go, and the row closed.
pub(crate) fn sent(ui: &mut Ui) -> Vec<Command> {
    let act = ui.session.noting.take().and_then(|noting| noting.sent());
    act.map(Command::Delivery).into_iter().collect()
}
