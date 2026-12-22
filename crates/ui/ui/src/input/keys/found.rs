//! Keys on Groove's `?` line: choose a row, Tab or Enter take it; a pick closes the band.

use groove_controllers::{AppState, Command};
use groove_types::Edit;

use super::super::{Key, Modifiers};
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::finder::Source;
use crate::finder::line::{self, Row, Then};
use crate::hit::Hits;
use crate::keymap::Keymap;
use crate::views::session::agent_pane::Band;

/// A key on the open `?` line.
pub(super) fn typed(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, hits): (&Keymap, &Hits),
) -> Vec<Command> {
    let plain = mods == Modifiers::default();
    let rows = line::rows(app, &ui.recent, &ui.agent.find.text());
    let chosen = ui.agent.offered.min(rows.len().saturating_sub(1));
    ui.agent.find.scroll = hits.typed().scroll;
    match key {
        Key::Up if plain && !rows.is_empty() => {
            ui.agent.offered = chosen.checked_sub(1).unwrap_or(rows.len() - 1)
        }
        Key::Down if plain && !rows.is_empty() => ui.agent.offered = (chosen + 1) % rows.len(),
        Key::Tab if plain => {
            if let Some(Then::Fill(text) | Then::Both(_, text)) =
                rows.get(chosen).map(|one| &one.then)
            {
                set(ui, text);
            }
        }
        Key::Enter => return taken(ui, app, rows.into_iter().nth(chosen)),
        Key::Escape if escaped(&mut ui.agent.find.input) => {}
        Key::Escape => super::prompt::closed(ui),
        key => {
            let took = typing((key, mods), &mut ui.agent.find.input, keymap);
            if took.changed {
                (ui.agent.find.follow, ui.agent.find.recalled) = (true, None);
                ui.agent.offered = 0;
            }
            let mut out = took.sent;
            out.extend(read(ui, app));
            return out;
        }
    }
    read(ui, app)
}

/// The band open on the `?` line, `source` named; shut when it already stands on it.
pub(crate) fn opened(ui: &mut Ui, app: &AppState, source: Source) -> Vec<Command> {
    let text = ui.agent.find.text();
    let on = line::sought(&text).map(|(one, _)| one) == Some(source);
    if ui.on_line() && ui.agent.band == Band::Find && on {
        ui.focus = crate::Focus::Middle;
        return Vec::new();
    }
    let mut out = super::prompt::opened(ui, app, Band::Find);
    if ui.prompting() {
        set(ui, &format!("{} ", source.word()));
        out.extend(read(ui, app));
    }
    out
}

/// The row at `at` taken, as a click on it does.
pub(crate) fn row_taken(ui: &mut Ui, app: &AppState, at: usize) -> Vec<Command> {
    let rows = line::rows(app, &ui.recent, &ui.agent.find.text());
    taken(ui, app, rows.into_iter().nth(at))
}

/// A row taken: the line it leaves, or its pick with the band closed.
fn taken(ui: &mut Ui, app: &AppState, row: Option<Row>) -> Vec<Command> {
    let Some(row) = row else {
        return Vec::new();
    };
    match row.then {
        Then::Fill(text) => set(ui, &text),
        Then::Both(picked, text) => {
            let mut out = crate::input::finding::picked(ui, app, picked);
            set(ui, &text);
            out.extend(read(ui, app));
            return out;
        }
        Then::Pick(picked) => {
            (ui.agent.find, ui.agent.sought) = (Default::default(), None);
            super::prompt::closed(ui);
            return crate::input::finding::picked(ui, app, picked);
        }
    }
    read(ui, app)
}

fn set(ui: &mut Ui, text: &str) {
    ui.agent.find = Default::default();
    ui.agent.find.edit(&Edit::Insert(text.to_string()));
    ui.agent.offered = 0;
}

/// What the line's source reads, asked once for each source and search.
fn read(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some((on, commands)) = line::asked(app, &ui.agent.find.text()) else {
        ui.agent.sought = None;
        return Vec::new();
    };
    if ui.agent.sought.as_ref() == Some(&on) {
        return Vec::new();
    }
    ui.agent.sought = Some(on);
    commands
}
