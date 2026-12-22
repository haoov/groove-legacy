//! Keys for the agent: in the middle they answer what it asks, Escape interrupts it; on its line
//! they type as into a note, and Enter sends.

use groove_controllers::{AppState, Command, agent, shell};
use groove_types::Edit;
use groove_types::chat::Entry;

use super::super::{Key, Modifiers, answer};
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::hit::Hits;
use crate::keymap::Keymap;
use crate::views::session::agent_pane::Band;
use crate::views::session::agent_pane::offered::offered;
use groove_ui_kit::base::ctx::Metrics;

/// The command line's input `band` given the keys, or the middle when it has them already.
pub(super) fn toggled(ui: &mut Ui, app: &AppState, band: Option<Band>) -> Vec<Command> {
    if ui.focus == crate::Focus::Drawer && ui.input() == band {
        ui.focus = crate::Focus::Middle;
        return Vec::new();
    }
    inputs(ui, app, band)
}

/// The command line on the line of `band`, with the keys.
pub(super) fn opened(ui: &mut Ui, app: &AppState, band: Band) -> Vec<Command> {
    inputs(ui, app, Some(band))
}

/// The command line on `band`'s line or its terminal, with the keys; a terminal opens if none runs.
pub(crate) fn inputs(ui: &mut Ui, app: &AppState, band: Option<Band>) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    if ui.focus != crate::Focus::Drawer {
        ui.agent.from = Some(ui.focus);
    }
    ui.focus = crate::Focus::Drawer;
    ui.set_input(band);
    if band.is_some() {
        ui.agent.line_mut().input.set_insert();
    }
    match app.shell.live(&session) {
        true => Vec::new(),
        false => {
            let open = shell::Command::Open {
                session,
                cols: 80,
                rows: 24,
            };
            vec![Command::Shell(open)]
        }
    }
}

/// A line done with: the command line back on the agent's line, the draft kept.
pub(super) fn closed(ui: &mut Ui) {
    ui.set_input(Some(Band::Agent));
}

/// A key while the pane has the keys and the prompt is shut.
pub(super) fn keyed((key, mods): (Key, Modifiers), ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if mods != Modifiers::default() {
        return Vec::new();
    }
    if let Some((id, button)) = answer::keyed(app, ui, key) {
        return answer::answered(ui, app, (&id, button));
    }
    match key {
        Key::Escape => interrupted(app),
        _ => Vec::new(),
    }
}

/// The agent's line with the keys, in INSERT with `typing`, else in NORMAL.
pub(super) fn lined(ui: &mut Ui, app: &AppState, typing: bool) -> Vec<Command> {
    let sent = opened(ui, app, Band::Agent);
    if !typing {
        ui.agent.line_mut().input.set_normal();
    }
    sent
}

/// `:` on a line in NORMAL other than the command line.
fn colon((key, mods): (Key, Modifiers), ui: &Ui, app: &AppState) -> bool {
    let lined = super::super::input_of(ui, app).is_some_and(|one| one.normal());
    let typed = key == Key::Char(':') && !mods.ctrl && !mods.alt;
    lined && typed && ui.agent.band != Band::Command
}

/// A key in the open prompt.
pub(super) fn typed(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, (hits, metrics)): (&Keymap, (&Hits, Metrics)),
) -> Vec<Command> {
    if colon((key, mods), ui, app) {
        return opened(ui, app, Band::Command);
    }
    match ui.agent.band {
        Band::Command => {
            let seen = (hits, metrics);
            return super::commanded::typed((key, mods), ui, app, (keymap, seen));
        }
        Band::Find => return super::found::typed((key, mods), ui, app, (keymap, hits)),
        Band::Agent => {}
    }
    let plain = mods == Modifiers::default();
    if let Some(took) = offering(key, plain, ui, app) {
        return took;
    }
    let prompt = &mut ui.agent.prompt;
    prompt.scroll = hits.typed().scroll;
    match key {
        Key::Up if plain && (prompt.is_empty() || prompt.recalled.is_some()) => {
            let back = prompt.recalled.unwrap_or(0) + 1;
            recalled(ui, app, back);
        }
        Key::Down if plain && prompt.recalled.is_some() => {
            let back = prompt.recalled.unwrap_or(1) - 1;
            recalled(ui, app, back);
        }
        Key::Enter if mods.shift => prompt.edit(&Edit::Newline),
        Key::Enter => return said(ui, app),
        Key::Escape if escaped(&mut prompt.input) => {}
        Key::Escape => ui.focus = crate::Focus::Middle,
        key => {
            let took = typing((key, mods), &mut prompt.input, keymap);
            if took.changed {
                (prompt.follow, prompt.recalled) = (true, None);
                (ui.agent.offered, ui.agent.hushed) = (0, false);
            }
            return took.sent;
        }
    }
    Vec::new()
}

/// A key on the commands `/` offers: Up and Down choose, Tab or Enter takes one, Escape puts them away.
fn offering(key: Key, plain: bool, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let offers = offered(app, ui);
    if offers.is_empty() || !plain {
        return None;
    }
    let chosen = ui.agent.offered.min(offers.len() - 1);
    let name = offers[chosen].label.to_string();
    let whole = ui.agent.prompt.text() == format!("/{name}");
    match key {
        Key::Up => ui.agent.offered = chosen.checked_sub(1).unwrap_or(offers.len() - 1),
        Key::Down => ui.agent.offered = (chosen + 1) % offers.len(),
        Key::Escape => ui.agent.hushed = true,
        Key::Tab => crate::input::ask::command(ui, &name),
        Key::Enter if !whole => crate::input::ask::command(ui, &name),
        _ => return None,
    }
    Some(Vec::new())
}

/// The user's message `back` from the newest into the prompt; 0 empties it, past the oldest changes nothing.
fn recalled(ui: &mut Ui, app: &AppState, back: usize) {
    let Some(session) = app.session.selected.as_ref() else {
        return;
    };
    let mine = app
        .agent
        .chat(session)
        .into_iter()
        .flat_map(|one| one.entries());
    let mut mine = mine.rev().filter_map(|one| match one {
        Entry::You(text) => Some(text.as_str()),
        _ => None,
    });
    match back.checked_sub(1).map(|at| mine.nth(at)) {
        None => ui.agent.prompt.recall(None),
        Some(Some(text)) => ui.agent.prompt.recall(Some((back, text))),
        Some(None) => {}
    }
}

/// The selected session's agent stopped where it stands.
fn interrupted(app: &AppState) -> Vec<Command> {
    let session = app.session.selected.clone();
    let stop = session.map(|session| Command::Agent(agent::Command::Interrupt { session }));
    stop.into_iter().collect()
}

/// What the prompt holds, sent to the selected session's agent; the prompt empties and closes, and the conversation shows its end.
fn said(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    let text = ui.agent.prompt.text().trim().to_string();
    if text.is_empty() {
        return Vec::new();
    }
    ui.agent.prompt = Default::default();
    ui.agent.prompt.input.set_normal();
    ui.agent.place = Default::default();
    vec![Command::Agent(agent::Command::Say { session, text })]
}
