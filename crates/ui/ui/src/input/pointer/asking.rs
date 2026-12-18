//! The popup that asks before a write or a loss: its answers, what it sets, and its keys.

use groove_controllers::{Command, agent, config, workspace};

use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::views::session::resources::{ObjectView, Write, Written};
use crate::{Asking, Overlay, Ui};

/// A click while the popup asks: an answer, a step, the prune, or anywhere else to keep.
pub(super) fn clicked(target: Option<Target>, ui: &mut Ui) -> Vec<Command> {
    match target {
        Some(Target::Confirm) => confirmed(ui),
        Some(Target::Step(by)) => stepped(ui, by),
        Some(Target::ArgoPrune) => pruned(ui),
        Some(Target::Popup) => Vec::new(),
        Some(Target::Cancel) => kept(ui),
        _ => kept(ui),
    }
}

/// Enter answers, Escape keeps, the arrows step a count; no other key gets past the popup.
pub(in crate::input) fn keyed((key, mods): (Key, Modifiers), ui: &mut Ui) -> Vec<Command> {
    if mods != Modifiers::default() {
        return Vec::new();
    }
    match key {
        Key::Enter => confirmed(ui),
        Key::Escape => kept(ui),
        Key::Up => stepped(ui, 1),
        Key::Down => stepped(ui, -1),
        _ => Vec::new(),
    }
}

fn kept(ui: &mut Ui) -> Vec<Command> {
    ui.close(|one| matches!(one, Overlay::Asking(_)));
    Vec::new()
}

/// The answer that closes a tab, deletes a path or a skill, writes the cluster or lets a source go.
fn confirmed(ui: &mut Ui) -> Vec<Command> {
    let asked = match ui.close(|one| matches!(one, Overlay::Asking(_))) {
        Some(Overlay::Asking(one)) => one,
        _ => return Vec::new(),
    };
    let command = match asked {
        Asking::Tab(path) => Command::Workspace(workspace::Command::CloseFile { path }),
        Asking::Path(path) => Command::Workspace(workspace::Command::Path(
            groove_controllers::workspace_service::PathOp::Delete { path },
        )),
        Asking::Row(written) => return written_now(ui, *written),
        Asking::TurnOff(source) => Command::Config(config::Command::TurnOff(source)),
        Asking::Unshare => {
            ui.settings.form.draft = None;
            Command::Config(config::Command::LeaveShared)
        }
        Asking::DeleteSkill(id) => Command::Agent(agent::Command::DeleteSkill { id }),
    };
    vec![command]
}

/// The write sent; a sync asked over an Application's diff opens its resources on the sync.
fn written_now(ui: &mut Ui, written: Written) -> Vec<Command> {
    let synced = matches!(written.write, Write::Sync { .. });
    let tab = ui.session.resources.tab_mut();
    if let Some(tab) = tab.filter(|one| synced && one.link == written.link) {
        tab.show(ObjectView::Resources);
    }
    vec![written.command()]
}

/// The scale asked, one step down or up.
fn stepped(ui: &mut Ui, by: i32) -> Vec<Command> {
    if let Some(Overlay::Asking(Asking::Row(written))) = &mut ui.overlay
        && let Write::Scale(count) = &mut written.write
    {
        *count = count.saturating_add_signed(by);
        ui.popup.asked = groove_types::Revision::next();
    }
    Vec::new()
}

/// The sync asked prunes, or no longer does.
fn pruned(ui: &mut Ui) -> Vec<Command> {
    if let Some(Overlay::Asking(Asking::Row(written))) = &mut ui.overlay
        && let Write::Sync { prune } = &mut written.write
    {
        *prune = !*prune;
        ui.popup.asked = groove_types::Revision::next();
    }
    Vec::new()
}
