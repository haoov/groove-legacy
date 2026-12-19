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
mod forge;
pub(crate) mod found;
mod graphs;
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
mod resources;
mod settings;
mod stream;
mod tabbed;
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
    if let Some(crate::Overlay::Keys(filter)) = ui.overlay.as_mut() {
        let (closed, sent) = keys_closed((key, mods), filter, &keymap);
        if closed {
            ui.overlay = None;
        }
        return sent;
    }
    if let Some(sent) = menu::in_menu((key, mods), ui, app, seen) {
        return sent;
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
        Some(Typed::Chart) => return graphs::in_form(key, mods, ui, app),
        None => {}
    }
    if let Some(commands) = asked::answered((key, mods), ui, app) {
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

/// A key in the `?` popup: whether it closes it, and what it sends.
fn keys_closed(
    (key, mods): (Key, Modifiers),
    filter: &mut crate::components::Input,
    keymap: &Keymap,
) -> (bool, Vec<Command>) {
    match key {
        Key::Escape => (!inputs::escaped(filter), Vec::new()),
        Key::Char('?') if filter.is_empty() => (true, Vec::new()),
        Key::Enter => (false, Vec::new()),
        key => (false, inputs::typing((key, mods), filter, keymap).sent),
    }
}

/// What a keymap action does, as its chord does it.
pub(super) fn run(action: Action, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    app::run(action, ui, app)
}

/// One keystroke in the chart form's field. True when what it holds changed.
pub(super) fn typing(key: Key, mods: Modifiers, field: &mut groove_ui_kit::widgets::Field) -> bool {
    match key {
        Key::Left => field.left(),
        Key::Right => field.right(),
        Key::Home => field.home(),
        Key::End => field.end(),
        Key::Backspace => return took(field, groove_ui_kit::widgets::Field::backspace),
        Key::Delete => return took(field, groove_ui_kit::widgets::Field::delete),
        Key::Char(c) if !mods.ctrl && !mods.alt => return took(field, |field| field.insert(c)),
        _ => {}
    }
    false
}

fn took<F>(field: &mut F, act: impl FnOnce(&mut F)) -> bool {
    act(field);
    true
}
