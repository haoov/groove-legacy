//! What a key does, by the pane that holds the keyboard.

mod agent;
pub(crate) mod app;
mod asked;
mod bar;
mod board;
mod carded;
pub(crate) mod chat;
mod code;
pub(crate) mod commanded;
mod copy;
mod counts;
mod cursor;
mod edited;
mod extended;
mod forge;
pub(crate) mod found;
mod grid;
mod inputs;
mod listed;
mod menu;
mod moves;
mod naming;
mod normal;
mod noting;
mod offered;
mod opened;
mod overview;
mod panes;
mod plan;
pub(crate) mod prompt;
mod rail;
mod resize;
mod resources;
mod rooms;
mod settings;
pub(crate) mod slash;
mod stream;
mod tabbed;
mod texted;
mod visual;
mod worded;

use groove_controllers::{AppState, Command};

use super::typed::Typed;
use super::{Key, Modifiers};
use crate::keymap::{Action, Keymap};
use crate::{Focus, Ui};

pub use agent::encode;
use agent::to_shell;
use bar::finding;
pub(in crate::input) use bar::refound;
use naming::in_name;
use noting::in_note;
use panes::{in_file, in_sidebar};
pub(in crate::input) use resources::search_changed;

pub(super) fn key_input(
    key: Key,
    mods: Modifiers,
    ui: &mut Ui,
    app: &AppState,
    seen: (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<Command> {
    let keymap = Keymap::of(app.config.config.as_ref());
    if let Some(action) = ui.settings.form.binding {
        return bound(action, key, mods, ui, app);
    }
    if ui.asking().is_some() {
        return super::pointer::keyed((key, mods), ui);
    }
    if let Some(sent) = menu::in_menu((key, mods), ui, app, seen) {
        return sent;
    }
    if ui.resizing {
        return resize::keyed(key, ui, seen.1);
    }
    if let Some(sent) = normal::led((key, mods), ui, app, seen) {
        return sent;
    }
    let (key, mods) = moves::arrowed((key, mods), (ui, app), &keymap);
    let panel = ui.board.open && ui.overlay.is_none() && !ui.settings.open;
    let reached = |one: &Action| !panel || board::reaches(*one);
    if let Some(action) = keymap.app(key, mods).filter(reached) {
        if let Some(nudge) = moves::nudge(action) {
            return resize::nudged(nudge, ui, seen.1);
        }
        return app::run(action, ui, app);
    }
    if ui.on_line() {
        return prompt::typed((key, mods), ui, app, (&keymap, seen));
    }
    match (ui.settings.open, panel) {
        (true, _) => settings::in_settings((key, mods), ui, app, seen),
        (false, true) => board::in_board((key, mods), ui, app, seen),
        (false, false) => in_session((key, mods), ui, app, &keymap, seen),
    }
}

/// On the session: its name, note, bar, search or find field when one has the keys, else the pane.
fn in_session(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
    seen: (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<Command> {
    match super::typed::keyed(ui, app) {
        Some(Typed::Naming) => return in_name((key, mods), ui, keymap),
        Some(Typed::Noting) => return in_note(key, mods, ui, keymap),
        Some(Typed::Search) => {
            return resources::in_resources((key, mods), ui, app, keymap);
        }
        Some(Typed::ArgoSearch) => return resources::in_argo((key, mods), ui, keymap),
        Some(Typed::Planning) => return plan::in_plan((key, mods), ui, app, keymap),
        None => {}
    }
    if let Some(commands) = asked::answered((key, mods), ui, app) {
        return commands;
    }
    if let Some(commands) = slash::keyed((key, mods), ui, app, (keymap, seen)) {
        return commands;
    }
    if let Some(commands) = finding((key, mods), ui, app, keymap, seen) {
        return commands;
    }
    if let Some(commands) = normal::keyed((key, mods), ui, app, (keymap, seen)) {
        return commands;
    }
    in_pane((key, mods), ui, app, keymap, seen)
}

/// No bar holds the keyboard: the pane that has it takes the key, after the chords it binds.
fn in_pane(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
    seen: (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<Command> {
    let raw = ui.on_terminal();
    if raw && keymap.is(Action::TerminalCopy, key, mods) {
        return copy::copied(ui.focus, app);
    }
    if ui.focus == Focus::Middle {
        if let Some(commands) = opened::chord((key, mods), ui, app, (keymap, seen)) {
            return commands;
        }
        if let Some(commands) = offered::in_list((key, mods), ui, app) {
            return commands;
        }
    }
    if stops_typing((key, mods), ui, app) {
        ui.switch_mode(app, crate::KeyMode::Normal);
        let editing = crate::editor::Editing::keyed(app, ui);
        let back =
            editing.and_then(|one| Some(one.edit(texted::settled(one.editor(app)?.buffer)?)));
        return back.into_iter().collect();
    }
    to_focused((key, mods), ui, app, (keymap, seen))
}

/// Esc in the code, alt+esc in a terminal, while they type.
fn stops_typing((key, mods): (Key, Modifiers), ui: &Ui, app: &AppState) -> bool {
    let typing = ui.key_mode(app) == crate::KeyMode::Insert;
    let esc = key == Key::Escape && !mods.ctrl && !mods.shift;
    match ui.region(app) {
        crate::Region::Code => typing && esc && !mods.alt,
        crate::Region::Terminal => typing && esc && mods.alt,
        _ => false,
    }
}

/// The key to the pane that has the keyboard.
fn to_focused(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, seen): (
        &Keymap,
        (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
    ),
) -> Vec<Command> {
    match ui.focus {
        Focus::Middle if ui.session.view == crate::View::Agent => {
            prompt::keyed((key, mods), ui, app)
        }
        Focus::Middle => in_file(key, mods, (ui, app), keymap),
        Focus::Drawer if ui.key_mode(app) == crate::KeyMode::Insert => {
            to_shell(key, mods, app).into_iter().collect()
        }
        Focus::Drawer => Vec::new(),
        Focus::Sidebar => in_sidebar((key, mods), ui, app, seen),
        Focus::Rail => rail::entered(key, ui, app, seen),
    }
}

/// The key pressed as the action's new chord; Esc gives up, and a chord needs ctrl or alt.
fn bound(action: Action, key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if key == Key::Escape && !mods.ctrl && !mods.alt {
        ui.settings.form.binding = None;
        return Vec::new();
    }
    if !mods.ctrl && !mods.alt {
        return Vec::new();
    }
    ui.settings.form.binding = None;
    let chord = crate::keymap::chord_of(key, mods);
    let keymap = crate::keymap::rebound(app.config.config.as_ref(), action, chord);
    vec![Command::Config(
        groove_controllers::config::Command::Rebind(keymap),
    )]
}

/// What a keymap action does, as its chord does it.
pub(super) fn run(action: Action, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    app::run(action, ui, app)
}
