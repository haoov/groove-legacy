//! The rail from the keyboard: a walk holds a session, `o` shows it, enter gives it the keys.

use groove_controllers::{AppState, Command, session};
use groove_types::SessionId;
use groove_ui_kit::base::ctx::Metrics;

use super::super::Key;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::rail::{FeedPane, SessionsPane};
use crate::views::session::agent_pane::Band;
use crate::{Focus, Ui};

/// What a NORMAL key does on the tab the rail shows.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if ui.rail.feeding {
        return super::grid::keyed::<FeedPane>(act, ui, app, seen);
    }
    match act {
        Normal::Show => Some(shown(ui, app, seen)),
        Normal::Rename => Some(renamed(ui, app, seen)),
        Normal::MoveDown | Normal::MoveUp => Some(moved(act == Normal::MoveDown, ui, app, seen)),
        act => super::grid::keyed::<SessionsPane>(act, ui, app, seen),
    }
}

/// An arrow walks as its NORMAL key does; enter shows the session held and gives it the keys.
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
    if act != Normal::Open || ui.rail.feeding {
        return acted(act, ui, app, seen).unwrap_or_default();
    }
    let session = held(ui, app, seen.0).is_some();
    let sent = shown(ui, app, seen);
    if session {
        ui.focus = Focus::Middle;
    }
    sent
}

/// What a click on the held row does, the keys kept on the rail.
fn shown(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let focus = ui.focus;
    let sent = super::grid::keyed::<SessionsPane>(Normal::Open, ui, app, seen);
    ui.focus = focus;
    sent.unwrap_or_default()
}

/// The session the rail holds, if a session's row is held.
fn held(ui: &Ui, app: &AppState, hits: &Hits) -> Option<SessionId> {
    match super::grid::held::<SessionsPane>(ui, app, hits)? {
        Target::Session(id) => Some(id),
        _ => None,
    }
}

/// An explorer held: shown, and the `:` line typed with `session rename`.
fn renamed(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let Some(id) = held(ui, app, seen.0) else {
        return Vec::new();
    };
    let explorer = app.session.open.iter().find(|one| one.session.id == id);
    if explorer.is_none_or(|one| one.session.task.is_some()) {
        return Vec::new();
    }
    let mut sent = vec![Command::Session(session::Command::Select { session: id })];
    sent.extend(super::prompt::opened(ui, app, Band::Command));
    ui.agent.command.input.set("session rename ");
    sent
}

/// The session held one place down or up its section.
fn moved(down: bool, ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let Some(id) = held(ui, app, seen.0) else {
        return Vec::new();
    };
    let Some(open) = app.session.open.iter().find(|one| one.session.id == id) else {
        return Vec::new();
    };
    let section = open.state.section;
    let order = app.session.in_section(section);
    let Some(at) = order.iter().position(|one| one.session.id == id) else {
        return Vec::new();
    };
    let index = match down {
        true => (at + 1).min(order.len() - 1),
        false => at.saturating_sub(1),
    };
    if index == at {
        return Vec::new();
    }
    let place = session::Command::Place {
        session: id,
        section,
        index,
    };
    vec![Command::Session(place)]
}
