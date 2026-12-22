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
    let buffer = editing.editor(app)?.buffer;
    let visual = ui.key_mode(app).visual();
    let times = ui.count.unwrap_or(1);
    let sent = |edits: Vec<Edit>| -> Vec<Command> {
        edits.into_iter().map(|one| editing.edit(one)).collect()
    };
    Some(match texted::acted(act, buffer, (visual, times))? {
        Texted::Edits(edits) => sent(edits),
        Texted::Copy(text) => {
            if visual.is_some() {
                ui.switch_mode(app, KeyMode::Normal);
            }
            vec![Command::Workspace(workspace::Command::CopyText { text })]
        }
        Texted::Type(edits) => {
            let typed = sent(edits);
            ui.switch_mode(app, KeyMode::Insert);
            typed
        }
    })
}
