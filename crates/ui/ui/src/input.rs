//! Keys and clicks to commands; the agent pane takes every key but the app ring, copy, file search and paste.

mod answer;
pub(crate) mod ask;
mod drift;
pub(crate) mod finding;
pub(crate) mod follow;
mod keys;
mod paste;
mod pointer;
mod rest;
mod reveal;
mod scroll;
mod selection;
mod typed;

use groove_controllers::{AppState, Command};

use crate::hit::{Cursor, Hits};
use crate::{Held, Ui};
use groove_ui_kit::base::ctx::Metrics;

pub use follow::{follow, land};
pub use keys::encode;
pub use paste::{Aim, aim};
pub use rest::{hovering, pointed, rest, resting, word};
pub use reveal::reveal;

/// Whether a session field holds the keys and types.
pub(crate) fn field_typed(ui: &Ui, app: &AppState) -> bool {
    typed::keyed(ui, app).is_some()
}

/// A key as the ui reads it, free of the window library's types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Escape,
    Enter,
    Tab,
    Backspace,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Char(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Key {
        key: Key,
        mods: Modifiers,
    },
    /// The left button went down here.
    Press {
        x: f32,
        y: f32,
        mods: Modifiers,
    },
    /// The pointer moved here while the button is down.
    Move {
        x: f32,
        y: f32,
    },
    Release,
    /// What the clipboard holds, for whatever has the keyboard.
    Paste(String),
    /// The right button went down here.
    Menu {
        x: f32,
        y: f32,
    },
    /// The middle button went down here.
    Middle {
        x: f32,
        y: f32,
    },
    /// The wheel or the trackpad, over this point.
    Scroll {
        x: f32,
        y: f32,
        delta: Delta,
    },
}

/// What a wheel reports: whole lines, or pixels from a trackpad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Delta {
    Lines { across: f32, down: f32 },
    Pixels { across: f32, down: f32 },
}

impl Delta {
    /// How far down it carries, in pixels, with `line` the height of one line.
    pub fn down(self, line: f32) -> f32 {
        match self {
            Delta::Lines { down, .. } => down * line,
            Delta::Pixels { down, .. } => down,
        }
    }

    /// How far across it carries, in pixels, with `step` the width of one.
    pub fn across(self, step: f32) -> f32 {
        match self {
            Delta::Lines { across, .. } => across * step,
            Delta::Pixels { across, .. } => across,
        }
    }
}

/// Mutates the ui's own state on the spot; returns the commands a domain action needs.
pub fn handle(
    input: Input,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    if matches!(
        input,
        Input::Key { .. } | Input::Press { .. } | Input::Menu { .. } | Input::Paste(_)
    ) {
        ui.settings.offered = true;
    }
    match input {
        Input::Key { key, mods } => keys::key_input(key, mods, ui, app, (hits, metrics)),
        Input::Press { x, y, mods } => pointer::press(x, y, mods, ui, app, hits, metrics),
        Input::Menu { x, y } => {
            pointer::asked(x, y, ui, app, hits, metrics);
            Vec::new()
        }
        Input::Middle { x, y } => pointer::middle(x, y, ui, app, hits),
        Input::Move { x, y } => pointer::moved(x, y, ui, app, hits, metrics),
        Input::Paste(text) => paste::pasted(&text, ui, app, (hits, metrics)),
        Input::Release => {
            let mut out = pointer::dropped(ui, app);
            match ui.held.take() {
                Some(Held::Clicking(grid)) => {
                    out.extend(selection::let_go(ui, app, grid, hits, metrics))
                }
                Some(Held::Selecting(grid)) => out.extend(selection::copied(app, grid)),
                Some(Held::Reading) => out.extend(pointer::read_out(ui, hits)),
                _ => {}
            }
            out
        }
        Input::Scroll { x, y, delta } => scroll::scroll((x, y), delta, ui, app, hits, metrics),
    }
}

/// Whether a popup or the agent's permission card takes Enter now.
pub fn asks(ui: &Ui, app: &AppState) -> bool {
    let card = app
        .session
        .selected
        .as_ref()
        .is_some_and(|session| !app.agent.permissions(session).is_empty());
    ui.asking().is_some() || card
}

/// The row under the pointer. True when it changed, and the window must redraw.
pub fn hover(ui: &mut Ui, hits: &Hits, x: f32, y: f32) -> bool {
    let at = hits.at(x, y);
    let changed = at != ui.hover;
    ui.hover = at;
    ui.at = (x, y);
    changed
}

/// The pointer: a drag in flight owns it, else whatever was drawn under it.
pub fn cursor(ui: &Ui, hits: &Hits, x: f32, y: f32) -> Cursor {
    match &ui.held {
        Some(Held::Edge(drag)) if drag.edge.upright() => Cursor::ColResize,
        Some(Held::Edge(_)) => Cursor::RowResize,
        Some(Held::Column(_)) => Cursor::ColResize,
        Some(Held::HalfRule) => match ui.session.halves.is_some_and(|one| one.beside) {
            true => Cursor::ColResize,
            false => Cursor::RowResize,
        },
        Some(Held::Chart) => match ui.session.graphs.drag.is_some_and(|one| one.sizing) {
            true => Cursor::Resize,
            false => Cursor::Grabbing,
        },
        _ => hits.cursor_at(x, y),
    }
}

/// What a palette row asks of the window, done as its chord or its click would.
pub(crate) fn acted(act: crate::palette::Act, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    use crate::palette::Act;
    use crate::views::session::View;
    match act {
        Act::Key(action) => return keys::run(action, ui, app),
        Act::Layout(view) => {
            ui.session.layout = view;
            ui.session.bring(View::Diff);
        }
        Act::Against(mode) => {
            ui.session.bring(View::Diff);
            let set = groove_controllers::workspace::Command::SetMode { mode };
            return vec![Command::Workspace(set)];
        }
        Act::Open(path) => {
            ui.session.bring(View::Files);
            ui.focus = crate::Focus::Middle;
            let open = groove_controllers::workspace::Command::OpenFile { path, at: None };
            return vec![Command::Workspace(open)];
        }
    }
    Vec::new()
}
