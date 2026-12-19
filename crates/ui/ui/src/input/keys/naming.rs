//! The name being typed in the tree: what it becomes, and what takes it back.

use groove_controllers::workspace_service::PathOp;
use groove_controllers::{Command, workspace};

use super::super::{Key, Modifiers};
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::keymap::Keymap;
use crate::views::session::{NameFor, Naming};

/// One keystroke while the tree is asking for a name.
pub(super) fn in_name((key, mods): (Key, Modifiers), ui: &mut Ui, keymap: &Keymap) -> Vec<Command> {
    let Some(naming) = ui.session.naming.as_mut() else {
        return Vec::new();
    };
    match key {
        Key::Escape if escaped(&mut naming.field) => {}
        Key::Escape => *ui.session.naming = None,
        Key::Enter => {
            let asked = op_of(naming);
            *ui.session.naming = None;
            return asked
                .map(|op| vec![Command::Workspace(workspace::Command::Path(op))])
                .unwrap_or_default();
        }
        key => return typing((key, mods), &mut naming.field, keymap).sent,
    }
    Vec::new()
}

/// What the name it holds asks of the worktree, or nothing while it is empty.
fn op_of(naming: &Naming) -> Option<PathOp> {
    let name = naming.named();
    if name.is_empty() {
        return None;
    }
    Some(match naming.asked {
        NameFor::File => PathOp::made(&naming.at, name, false),
        NameFor::Folder => PathOp::made(&naming.at, name, true),
        NameFor::Rename => PathOp::renamed(&naming.at, name),
        NameFor::Copy => PathOp::copied(&naming.at, name),
    })
}
