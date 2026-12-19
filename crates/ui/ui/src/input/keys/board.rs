//! The keys of the board's panel: walk the rows, switch the list, find, reorder, act, close.

use groove_controllers::{AppState, Command, task};

use super::super::{Key, Modifiers};
use super::inputs::escaped;
use crate::Ui;
use crate::hit::Hits;
use crate::keymap::{Action, Keymap};
use crate::views::board::{self, BoardPane, Find, Item};
use groove_ui_kit::base::ctx::Metrics;

/// The chords that still act while the panel stands: itself, the palette and Settings.
pub(super) fn reaches(action: Action) -> bool {
    matches!(action, Action::Board | Action::Palette | Action::Settings)
}

/// A key while the panel has the keys: its find row's first while it types.
pub(super) fn in_board(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let typing = ui.board.find.as_ref().is_some_and(|one| one.typing);
    let keymap = Keymap::of(app.config.config.as_ref());
    if typing && let Some(commands) = found((key, mods), ui, &keymap) {
        return commands;
    }
    match key {
        Key::Escape if ui.board.find.is_some() => *ui.board.find = None,
        Key::Escape => ui.board.open = false,
        Key::Tab => {
            let list = ui.board.list.stepped(!mods.shift);
            ui.board.show(list);
        }
        Key::Char('f') if mods.ctrl => {
            ui.board.find.get_or_insert_with(Find::default).typing = true;
        }
        Key::Up | Key::Down if mods.alt => return moved(ui, app, key == Key::Up),
        Key::Enter => return crate::input::pointer::board_went(ui, app, mods.ctrl),
        key if !mods.ctrl && !mods.alt => {
            let act = super::grid::bare(key);
            let keyed = act.and_then(|act| super::grid::keyed::<BoardPane>(act, ui, app, seen));
            return keyed.unwrap_or_default();
        }
        _ => {}
    }
    Vec::new()
}

/// The find row typed in: Escape closes it, Enter hands the keys back, the rest edits it.
fn found((key, mods): (Key, Modifiers), ui: &mut Ui, keymap: &Keymap) -> Option<Vec<Command>> {
    let find = ui.board.find.as_mut()?;
    match key {
        Key::Escape if escaped(&mut find.query) => {}
        Key::Escape => *ui.board.find = None,
        Key::Enter => find.typing = false,
        Key::Up | Key::Down | Key::Tab => return None,
        key => {
            let took = super::inputs::typing((key, mods), &mut find.query, keymap);
            if took.changed {
                ui.board.let_go();
            }
            return Some(took.sent);
        }
    }
    Some(Vec::new())
}

/// The task selected in Up next moved a row up or down the user's order, while no header sorts it.
fn moved(ui: &mut Ui, app: &AppState, up: bool) -> Vec<Command> {
    if ui.board.sort().is_some() {
        return Vec::new();
    }
    let items = board::items(app, ui);
    let id = |at: usize| match items.get(at) {
        Some(Item::Next(one, _)) => Some(one.external_id.clone()),
        _ => None,
    };
    let Some(at) = board::selected(app, ui) else {
        return Vec::new();
    };
    let Some(external_id) = id(at) else {
        return Vec::new();
    };
    let before = match up {
        true if at > 0 => id(at - 1),
        false if at + 1 < items.len() => id(at + 2),
        _ => return Vec::new(),
    };
    let landing = task::Landing {
        external_id,
        before,
    };
    vec![Command::Task(task::Command::Plan(landing))]
}
