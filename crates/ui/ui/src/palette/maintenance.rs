//! A task marked as maintenance or no longer, from the palette.

use groove_controllers::session_service::Open;
use groove_controllers::{Command, session};

use super::Entry;

pub(super) fn entries(open: &Open) -> Vec<Entry> {
    if open.session.task.is_none() {
        return Vec::new();
    }
    let id = open.session.id.clone();
    let on = !open.state.maintenance;
    let label = match on {
        true => "Mark as maintenance task",
        false => "Unmark maintenance task",
    };
    let mark = session::Command::SetMaintenance { session: id, on };
    vec![Entry::command("Session", label, Command::Session(mark))]
}
