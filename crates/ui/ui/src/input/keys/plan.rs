//! A step's words typed on the PLAN card: Enter keeps them, Esc lets them go.

use groove_controllers::{AppState, Command, plan};
use groove_types::Op;

use super::super::{Key, Modifiers};
use super::inputs::escaped;
use crate::Ui;
use crate::keymap::Keymap;

pub(super) fn in_plan(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
) -> Vec<Command> {
    let Some(typing) = ui.session.planning.as_mut() else {
        return Vec::new();
    };
    match key {
        Key::Escape if escaped(&mut typing.field) => {}
        Key::Escape => *ui.session.planning = None,
        Key::Enter => return kept(ui, app),
        key => return super::inputs::typing((key, mods), &mut typing.field, keymap).sent,
    }
    Vec::new()
}

/// The words kept as the step's, or as a new step with the field left open for the next.
fn kept(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(typing) = ui.session.planning.take() else {
        return Vec::new();
    };
    let text = typing.field.text().trim().to_string();
    let Some(open) = app.session.selected().filter(|_| !text.is_empty()) else {
        return Vec::new();
    };
    let op = match typing.step {
        Some(id) => Op::Edit { id, text },
        None => {
            *ui.session.planning = Some(Default::default());
            Op::Add { text, before: None }
        }
    };
    let session = open.session.id.clone();
    vec![Command::Plan(plan::Command::Change {
        session,
        ops: vec![op],
    })]
}
