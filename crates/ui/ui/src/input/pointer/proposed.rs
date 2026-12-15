//! What a click on the card of a command the agent proposed does: type it into the last terminal
//! after `>>` and run it, type it there to edit, or drop it.

use groove_controllers::{AppState, Command, shell};
use groove_types::chat::Entry;
use groove_ui_kit::base::ctx::Metrics;

use crate::hit::Target;
use crate::views::session::agent_pane::proposed::ProposedAct;
use crate::{Focus, Ui};

pub(in crate::input) fn acted(
    target: &Target,
    ui: &mut Ui,
    app: &AppState,
    metrics: Metrics,
) -> Option<Vec<Command>> {
    let Target::Proposed(id, act) = target else {
        return None;
    };
    let session = app.session.selected.clone()?;
    let line = proposed(app, id)?;
    let text = match act {
        ProposedAct::Drop => {
            ui.agent.dropped.push(id.clone());
            return Some(Vec::new());
        }
        ProposedAct::Run => format!(">> {line}\r"),
        ProposedAct::Edit => format!(">> {line}"),
    };
    ui.agent.typed.push(id.clone());
    if *act == ProposedAct::Edit {
        ui.focus = Focus::Drawer;
        ui.set_input(None);
    }
    let listed = app
        .shell
        .shells(&session)
        .is_some_and(|one| one.tabs.len() > 1);
    let (cols, rows) = super::shell::sized(ui, metrics, (1, listed));
    let typed = shell::Command::Type {
        session,
        text,
        cols,
        rows,
    };
    Some(vec![Command::Shell(typed)])
}

/// The line the selected session's agent proposed in the tool call `id`.
fn proposed(app: &AppState, id: &str) -> Option<String> {
    let session = app.session.selected.as_ref()?;
    let entries = app.agent.chat(session)?.entries();
    entries.iter().find_map(|one| match one {
        Entry::Proposed(one) if one.id == id => Some(one.line.clone()),
        _ => None,
    })
}
