//! The rail from the keyboard: its sessions or its feed walked as a pane of the grid.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use super::super::Key;
use crate::hit::Hits;
use crate::keymap::Normal;
use crate::views::rail::{FeedPane, SessionsPane};
use crate::{Focus, Ui};

/// What a NORMAL key does on the tab the rail shows.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    match ui.rail.feeding {
        true => super::grid::keyed::<FeedPane>(act, ui, app, seen),
        false => super::grid::keyed::<SessionsPane>(act, ui, app, seen),
    }
}

/// An arrow walks as its NORMAL key does; enter on a session gives the keys to its workspace.
pub(super) fn entered(
    key: Key,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let act = match key {
        Key::Down => Normal::Down,
        Key::Up => Normal::Up,
        Key::Home => Normal::Top,
        Key::End => Normal::Bottom,
        Key::PageDown => Normal::HalfDown,
        Key::PageUp => Normal::HalfUp,
        Key::Enter => Normal::Open,
        _ => return Vec::new(),
    };
    if act != Normal::Open {
        return acted(act, ui, app, seen).unwrap_or_default();
    }
    let held = super::grid::held::<SessionsPane>(ui, app, seen.0);
    let on_session = matches!(held, Some(crate::hit::Target::Session(_)));
    if !ui.rail.feeding && (on_session || held.is_none()) {
        ui.focus = Focus::Middle;
        return Vec::new();
    }
    acted(Normal::Open, ui, app, seen).unwrap_or_default()
}
