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
        Key::Enter => return Some(picked(ui, app, seen.0)),
        Key::Down | Key::Char('j') => Normal::Down,
        Key::Up | Key::Char('k') => Normal::Up,
        Key::Char('g') => Normal::Top,
        Key::Char('G') => Normal::Bottom,
        _ => return None,
    };
    Some(super::grid::keyed::<MenuPane>(act, ui, app, seen).unwrap_or_default())
}

/// The held row picked, as a click on it would.
fn picked(ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    match super::grid::held::<MenuPane>(ui, app, hits) {
        Some(Target::MenuRow(at)) => crate::input::pointer::menu_chosen(at, ui),
        _ => Vec::new(),
    }
}
