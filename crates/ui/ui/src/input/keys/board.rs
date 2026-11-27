//! The keys of the board's panel: walk the rows, switch the list, find, reorder, act, close.

use groove_controllers::{AppState, Command, task};

use super::super::{Key, Modifiers};
use crate::Ui;
use crate::hit::{Hits, Scroller};
use crate::keymap::Action;
use crate::views::board::{self, Find, Item};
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
    if typing && let Some(commands) = found((key, mods), ui) {
        return commands;
    }
    match key {
        Key::Escape if ui.board.find.is_some() => ui.board.find = None,
        Key::Escape => ui.board.open = false,
        Key::Tab => {
            let list = ui.board.list.stepped(!mods.shift);
            ui.board.show(list);
        }
        Key::Char('f') if mods.ctrl => {
            ui.board.find.get_or_insert_with(Find::default).typing = true;
        }
        Key::Up | Key::Down if mods.alt => return moved(ui, app, key == Key::Up),
        Key::Up | Key::Down => walked(ui, app, key == Key::Up, seen),
        Key::Enter => return crate::input::pointer::board_went(ui, app, mods.ctrl),
        _ => {}
    }
    Vec::new()
}

/// The find row typed in: Escape closes it, Enter hands the keys back, the rest edits it.
fn found((key, mods): (Key, Modifiers), ui: &mut Ui) -> Option<Vec<Command>> {
    let find = ui.board.find.as_mut()?;
    match key {
        Key::Escape => ui.board.find = None,
        Key::Enter => find.typing = false,
        Key::Up | Key::Down | Key::Tab => return None,
        key => {
            if super::typing(key, mods, &mut find.query) {
                (ui.board.selected, ui.board.scroll) = (None, 0.0);
            }
        }
    }
    Some(Vec::new())
}

/// The selection a row up or down, the list scrolled as little as it takes to show it.
fn walked(ui: &mut Ui, app: &AppState, up: bool, (hits, metrics): (&Hits, Metrics)) {
    let count = board::items(app, ui).len();
    if count == 0 {
        return;
    }
    let at = match (ui.board.selected, up) {
        (None, _) => 0,
        (Some(at), true) => at.saturating_sub(1),
        (Some(at), false) => (at + 1).min(count - 1),
    };
    ui.board.selected = Some(at);
    let (tall, extent) = (metrics.tokens().row, hits.extent(Scroller::Board));
    let room = (count as f32 * tall - extent).max(0.0);
    let top = at as f32 * tall;
    let offset = ui.board.scroll.min(top).max(top + tall - room);
    ui.board.scroll = offset.clamp(0.0, extent.max(0.0));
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
    let Some(at) = ui.board.selected else {
        return Vec::new();
    };
    let Some(external_id) = id(at) else {
        return Vec::new();
    };
    let (to, before) = match up {
        true if at > 0 => (at - 1, id(at - 1)),
        false if at + 1 < items.len() => (at + 1, id(at + 2)),
        _ => return Vec::new(),
    };
    ui.board.selected = Some(to);
    let landing = task::Landing {
        external_id,
        before,
    };
    vec![Command::Task(task::Command::Plan(landing))]
}
