//! The clipboard into whatever holds the keyboard, and where a paste would land.

use groove_controllers::{AppState, Command};

use super::keys;
use super::typed::{self, Typed};
use crate::hit::Hits;
use crate::views::session::agent_pane::Band;
use crate::{Focus, Ui};
use groove_ui_kit::base::ctx::Metrics;

type Seen<'a> = (&'a Hits, Metrics);

/// What holds the keyboard for a paste.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sink {
    Settings,
    Board,
    Field(Typed),
    Find,
    Agent,
    Terminal,
    Buffer,
}

/// Where a paste would land now: the field, the session, and the shell for a terminal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aim {
    sink: Option<Sink>,
    session: Option<groove_types::SessionId>,
    shell: Option<u64>,
}

pub fn aim(ui: &Ui, app: &AppState) -> Aim {
    let sink = sink(ui, app);
    let session = app.session.selected.clone();
    let shell = match sink {
        Some(Sink::Terminal) => session
            .as_ref()
            .and_then(|one| app.shell.shells(one))
            .and_then(|one| one.focused()),
        _ => None,
    };
    Aim {
        sink,
        session,
        shell,
    }
}

fn sink(ui: &Ui, app: &AppState) -> Option<Sink> {
    if ui.on_line() {
        return Some(Sink::Agent);
    }
    if ui.settings.open {
        return Some(Sink::Settings);
    }
    if ui.board.open {
        return Some(Sink::Board);
    }
    if let Some(typed) = typed::keyed(ui, app) {
        return Some(Sink::Field(typed));
    }
    let session = &ui.session;
    if session.finds() && session.find.as_ref().is_some_and(|find| find.typing) {
        return Some(Sink::Find);
    }
    Some(match ui.focus {
        Focus::Middle if ui.session.view == crate::View::Agent => Sink::Agent,
        Focus::Drawer => Sink::Terminal,
        _ => Sink::Buffer,
    })
}

/// The clipboard into whatever holds the keyboard: a field here, a buffer by command.
pub(super) fn pasted(text: &str, ui: &mut Ui, app: &AppState, seen: Seen) -> Vec<Command> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    match sink(ui, app) {
        Some(Sink::Settings) => return pasted_in_settings(text, ui, app),
        Some(Sink::Board) => {
            let find = ui.board.find.get_or_insert_with(Default::default);
            find.query.paste(text);
            find.typing = true;
            (ui.board.selected, ui.board.scroll) = (None, 0.0);
        }
        Some(Sink::Field(typed)) => return pasted_in_field(typed, text, ui),
        Some(Sink::Find) => return pasted_in_find(text, ui, app, seen),
        Some(Sink::Agent) => {
            let edit = match ui.agent.band {
                Band::Agent => lines(text),
                _ => groove_types::Edit::Insert(one_line(text)),
            };
            ui.agent.line_mut().edit(&edit);
            ui.focus = Focus::Drawer;
            ui.set_input(Some(ui.agent.band));
        }
        Some(Sink::Terminal) => return typed_at_shell(text, app),
        Some(Sink::Buffer) => return pasted_in_buffer(text, ui, app),
        None => {}
    }
    Vec::new()
}

/// The clipboard into the session's field that has the keys, as typing it would.
fn pasted_in_field(typed: Typed, text: &str, ui: &mut Ui) -> Vec<Command> {
    let session = &mut ui.session;
    match typed {
        Typed::Naming => {
            if let Some(naming) = session.naming.as_mut() {
                naming.field.paste(text);
            }
        }
        Typed::Chart => {
            if let Some(form) = session.graphs.form.as_mut() {
                form.field().paste(text);
            }
        }
        Typed::Noting => {
            if let Some(noting) = session.noting.as_mut() {
                noting.buffer.edit(&lines(text));
            }
        }
        Typed::Search => {
            session.resources.search.paste(text);
            keys::search_changed(ui);
        }
        Typed::Planning => {
            if let Some(planning) = session.planning.as_mut() {
                planning.field.paste(text);
            }
        }
        Typed::ArgoSearch => {
            if let Some(tab) = session.resources.tab_mut() {
                tab.argo.search.paste(text);
                tab.place = Default::default();
            }
        }
    }
    Vec::new()
}

/// Text for a buffer of many lines: as pasted, its carriage returns gone.
/// The pasted lines joined by a space, as the `:` line holds one.
fn one_line(text: &str) -> String {
    let lines = text.lines().map(str::trim).filter(|one| !one.is_empty());
    lines.collect::<Vec<_>>().join(" ")
}

fn lines(text: &str) -> groove_types::Edit {
    groove_types::Edit::Insert(text.replace('\r', ""))
}

fn pasted_in_find(text: &str, ui: &mut Ui, app: &AppState, seen: Seen) -> Vec<Command> {
    if let Some(find) = ui.session.find.as_mut() {
        find.query.paste(text);
    }
    keys::refound(ui, app, seen)
}

/// The clipboard into the buffer the keyboard edits.
fn pasted_in_buffer(text: &str, ui: &Ui, app: &AppState) -> Vec<Command> {
    crate::editor::Editing::keyed(app, ui)
        .and_then(|one| one.pasted(text))
        .into_iter()
        .collect()
}

/// The clipboard in the search while typing, else at a running sign-in.
fn pasted_in_settings(text: &str, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if ui.settings.typing {
        ui.settings.search.paste(text);
        return Vec::new();
    }
    if let Some(field) = ui.settings.draft.as_mut().and_then(|one| one.focused()) {
        field.paste(text.trim());
        return Vec::new();
    }
    if app.config.login.is_none() {
        return Vec::new();
    }
    let paste = groove_controllers::config::Command::PasteLogin {
        text: text.to_string(),
    };
    vec![Command::Config(paste)]
}

/// The clipboard at the open session's selected terminal.
fn typed_at_shell(text: &str, app: &AppState) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    let Some(id) = app.shell.shells(&session).and_then(|one| one.focused()) else {
        return Vec::new();
    };
    let text = text.to_string();
    vec![Command::Shell(groove_controllers::shell::Command::Paste {
        session,
        id,
        text,
    })]
}
