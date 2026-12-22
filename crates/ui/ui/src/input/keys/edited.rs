//! NORMAL and VISUAL on the code: the text keys every line shares, sent to the editor.

use groove_controllers::{AppState, Command, workspace};
use groove_types::Edit;

use super::texted::{self, Texted};
use crate::editor::Editing;
use crate::keymap::Normal;
use crate::{KeyMode, Ui};

/// What a text key does on the code; `None` when it is none of them.
pub(super) fn acted(act: Normal, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let editing = Editing::keyed(app, ui)?;
    if crate::keymap::edits(act) && !editing.writes(app) {
        return Some(Vec::new());
    }
    let buffer = editing.editor(app)?.buffer;
    let visual = ui.key_mode(app).visual();
    let times = ui.count.unwrap_or(1);
    let sent = |edits: Vec<Edit>| -> Vec<Command> {
        edits.into_iter().map(|one| editing.edit(one)).collect()
    };
    let (out, mode) = match texted::acted(act, buffer, (visual, times))? {
        Texted::Edits(edits) => (sent(edits), None),
        Texted::Copy(text) => (vec![copied(text)], Some(KeyMode::Normal)),
        Texted::Type(edits) => (sent(edits), Some(KeyMode::Insert)),
        Texted::Cut {
            copy,
            edits,
            typing,
        } => {
            let mode = if typing {
                KeyMode::Insert
            } else {
                KeyMode::Normal
            };
            let copy = copy.map(copied).into_iter().collect();
            ([copy, sent(edits)].concat(), Some(mode))
        }
        Texted::Put(edits) => {
            let read = Command::Workspace(workspace::Command::ReadClipboard);
            ([sent(edits), vec![read]].concat(), Some(KeyMode::Normal))
        }
    };
    match mode {
        Some(KeyMode::Normal) if visual.is_none() => {}
        Some(mode) => ui.switch_mode(app, mode),
        None => {}
    }
    Some(out)
}

fn copied(text: String) -> Command {
    Command::Workspace(workspace::Command::CopyText { text })
}
