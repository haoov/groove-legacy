//! What a key does, by the pane that holds the keyboard.

mod agent;
pub(crate) mod app;
mod bar;
mod board;
pub(crate) mod chat;
mod code;
pub(crate) mod commanded;
mod copy;
mod forge;
pub(crate) mod found;
mod graphs;
mod grid;
mod listed;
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
mod resources;
mod tabbed;
mod worded;

use groove_controllers::{AppState, Command};

use super::typed::Typed;
use super::{Key, Modifiers};
use crate::keymap::{Action, Keymap};
use crate::views::settings::Draft;
use crate::{Focus, Ui};

pub use agent::encode;
use agent::to_shell;
pub(in crate::input) use bar::refound;
use bar::{finding, typing};
use naming::in_name;
use noting::in_note;
use panes::{in_file, in_rail, in_sidebar};
pub(in crate::input) use resources::search_changed;

pub(super) fn key_input(
    key: Key,
    mods: Modifiers,
    ui: &mut Ui,
    app: &AppState,
    seen: (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<Command> {
    let keymap = Keymap::of(app.config.config.as_ref());
    if let Some(action) = ui.settings.binding {
        return bound(action, key, mods, ui, app);
    }
    if ui.asking().is_some() {
        return super::pointer::keyed((key, mods), ui);
    }
    if let Some(crate::Overlay::Keys(filter)) = ui.overlay.as_mut() {
        if keys_closed((key, mods), filter) {
            ui.overlay = None;
        }
        return Vec::new();
    }
    if ui.menu().is_some() && key == Key::Escape {
        ui.overlay = None;
        return Vec::new();
    }
    let (key, mods) = moves::arrowed((key, mods), (ui, app), &keymap);
    let panel = ui.board.open && ui.overlay.is_none() && !ui.settings.open;
    let reached = |one: &Action| !panel || board::reaches(*one);
    if let Some(action) = keymap.app(key, mods).filter(reached) {
        if let Some(nudge) = moves::nudge(action) {
            let inside = ui.focus.in_middle();
            if inside && ui.session.nudge(nudge) {
                return Vec::new();
            }
            super::pointer::nudged(ui, nudge, seen.1);
            let keep = groove_controllers::config::Command::KeepPanes(ui.split.panes());
            return vec![Command::Config(keep)];
        }
        return app::run(action, ui, app);
    }
    if ui.on_line() {
        return prompt::typed((key, mods), ui, app, (&keymap, seen.0));
    }
    match (ui.settings.open, panel) {
        (true, _) => in_settings(key, mods, ui, app),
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
        Some(Typed::Naming) => return in_name(key, mods, ui),
        Some(Typed::Noting) => return in_note(key, mods, ui, keymap),
        Some(Typed::Search) => {
            return resources::in_resources((key, mods), ui, app);
        }
        Some(Typed::ArgoSearch) => return resources::in_argo((key, mods), ui),
        Some(Typed::Planning) => return plan::in_plan((key, mods), ui, app),
        Some(Typed::Chart) => return graphs::in_form(key, mods, ui, app),
        None => {}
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
        if let Some(commands) = resources::in_table((key, mods), ui, app, seen) {
            return commands;
        }
        if let Some(commands) = offered::in_list((key, mods), ui, app) {
            return commands;
        }
    }
    if ui.focus == Focus::Drawer
        && let Some(commands) = opened::in_terminal((key, mods), app, keymap)
    {
        return commands;
    }
    if stops_typing((key, mods), ui, app) {
        ui.switch_mode(app, crate::KeyMode::Normal);
        return Vec::new();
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
        Focus::Drawer => to_shell(key, mods, app).into_iter().collect(),
        Focus::Sidebar => in_sidebar((key, mods), ui, app, seen),
        Focus::Rail => {
            let half = panes::rail_half(ui, seen.1);
            in_rail(key, ui, app, half)
        }
    }
}

/// The key pressed as the action's new chord; Esc gives up, and a chord needs ctrl or alt.
fn bound(action: Action, key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if key == Key::Escape && !mods.ctrl && !mods.alt {
        ui.settings.binding = None;
        return Vec::new();
    }
    if !mods.ctrl && !mods.alt {
        return Vec::new();
    }
    ui.settings.binding = None;
    let chord = crate::keymap::chord_of(key, mods);
    let keymap = crate::keymap::rebound(app.config.config.as_ref(), action, chord);
    vec![Command::Config(
        groove_controllers::config::Command::Rebind(keymap),
    )]
}

/// Settings holds the keyboard: the search, a source's field, a running sign-in, else Esc back.
fn in_settings(key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let settings = &mut ui.settings;
    let signing_in = app.config.login.is_some();
    if let Some(draft) = settings.draft.as_mut().filter(|one| one.at.is_some()) {
        return in_draft(key, mods, draft);
    }
    match (key, settings.typing) {
        (Key::Escape | Key::Enter, true) => settings.typing = false,
        (key, true) => {
            typing(key, mods, &mut settings.search);
        }
        (key, false) if signing_in => {
            let Some(bytes) = encode(key, mods) else {
                return Vec::new();
            };
            let send = groove_controllers::config::Command::SendLogin { bytes };
            return vec![Command::Config(send)];
        }
        (Key::Escape, false) => return ui.close_settings(),
        _ => {}
    }
    Vec::new()
}

/// A source's fields: Tab to the next, Enter to connect, Esc to let go of them.
fn in_draft(key: Key, mods: Modifiers, draft: &mut Draft) -> Vec<Command> {
    match key {
        Key::Escape => draft.at = None,
        Key::Tab => draft.next(),
        Key::Enter => {
            draft.at = None;
            return vec![draft.command()];
        }
        key => {
            if let Some(field) = draft.focused() {
                typing(key, mods, field);
            }
        }
    }
    Vec::new()
}

/// A key in the `?` popup; true when it closes it.
fn keys_closed((key, mods): (Key, Modifiers), filter: &mut String) -> bool {
    match key {
        Key::Escape => return true,
        Key::Char('?') if filter.is_empty() => return true,
        Key::Backspace => _ = filter.pop(),
        Key::Char(c) if !mods.ctrl && !mods.alt => filter.push(c),
        _ => {}
    }
    false
}

/// What a keymap action does, as its chord does it.
pub(super) fn run(action: Action, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    app::run(action, ui, app)
}
