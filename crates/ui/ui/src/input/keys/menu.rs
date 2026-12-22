//! An open menu's keys: its rows walked, enter picking the held one, escape closing it.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use super::super::{Key, Modifiers};
use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::overlays::actions::MenuPane;

/// What `key` does while a menu stands open; `None` when it is none of the menu's keys.
pub(super) fn in_menu(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    ui.menu()?;
    let act = match key {
        Key::Escape => {
            ui.overlay = None;
            return Some(Vec::new());
        }
        _ if mods.ctrl || mods.alt => return None,
        Key::Enter => return Some(picked(ui, app, seen)),
        Key::Down | Key::Char('j') => Normal::Down,
        Key::Up | Key::Char('k') => Normal::Up,
        Key::Char('g') => Normal::Top,
        Key::Char('G') => Normal::Bottom,
        Key::Char(key) => return Some(lettered(key, ui, app, seen)),
        _ => return None,
    };
    Some(super::grid::keyed::<MenuPane>(act, ui, app, seen).unwrap_or_default())
}

/// The held row picked, as a click on it would.
fn picked(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let held = super::grid::held::<MenuPane>(ui, app, seen.0);
    if let Some(act) = crate::input::pointer::act_picked(&held, ui) {
        return crate::input::pointer::pressed(act, ui, app, seen);
    }
    match held {
        Some(Target::MenuRow(at)) => crate::input::pointer::menu_chosen(at, ui),
        _ => Vec::new(),
    }
}

/// The row action on `key` pressed; the menu closes on any letter.
fn lettered(key: char, ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let act = ui
        .menu()
        .and_then(|menu| menu.acts.iter().find(|one| one.key == key));
    let act = act.map(|one| one.target.clone());
    ui.overlay = None;
    act.map(|act| crate::input::pointer::pressed(act, ui, app, seen))
        .unwrap_or_default()
}
