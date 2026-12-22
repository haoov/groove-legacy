//! Keys on Groove's `:` line: choose a row, Tab its next word, Enter runs or takes it whole.

use groove_controllers::{AppState, Command};
use groove_types::Edit;

use super::super::{Key, Modifiers};
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::hit::Hits;
use crate::keymap::Keymap;
use crate::palette::Act;
use crate::palette::line::{self, Entered};
use groove_ui_kit::base::ctx::Metrics;

/// A key on the open `:` line.
pub(super) fn typed(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, (hits, metrics)): (&Keymap, (&Hits, Metrics)),
) -> Vec<Command> {
    let plain = mods == Modifiers::default();
    let text = ui.agent.command.text();
    let rows = line::rows(app, &text);
    let chosen = ui.agent.offered.min(rows.len().saturating_sub(1));
    ui.agent.command.scroll = hits.typed().scroll;
    match key {
        Key::Up if plain && !rows.is_empty() => {
            ui.agent.offered = chosen.checked_sub(1).unwrap_or(rows.len() - 1)
        }
        Key::Down if plain && !rows.is_empty() => ui.agent.offered = (chosen + 1) % rows.len(),
        Key::Tab if plain => {
            if let Some(row) = rows.get(chosen) {
                set(ui, &row.next);
            }
        }
        Key::Enter => return entered(ui, app, (&text, chosen), (hits, metrics)),
        Key::Escape if escaped(&mut ui.agent.command.input) => {}
        Key::Escape => super::prompt::closed(ui),
        key => {
            let took = typing((key, mods), &mut ui.agent.command.input, keymap);
            if took.changed {
                (ui.agent.command.follow, ui.agent.command.recalled) = (true, None);
                ui.agent.offered = 0;
            }
            let mut out = took.sent;
            out.extend(refreshed(ui, app));
            return out;
        }
    }
    refreshed(ui, app)
}

/// The row at `at` taken whole, as a click on it does.
pub(crate) fn row_taken(ui: &mut Ui, app: &AppState, at: usize) -> Vec<Command> {
    let rows = line::rows(app, &ui.agent.command.text());
    if let Some(row) = rows.get(at) {
        set(ui, &row.whole);
    }
    refreshed(ui, app)
}

/// Enter: a whole line runs and the band closes; else the chosen row stands in the line.
fn entered(
    ui: &mut Ui,
    app: &AppState,
    (text, chosen): (&str, usize),
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    match line::entered(app, text, chosen) {
        Entered::Ran(mut outcome) => {
            (ui.agent.command, ui.agent.refreshed) = (Default::default(), None);
            super::prompt::closed(ui);
            let split = match outcome.act.take_if(|one| matches!(one, Act::Split(_))) {
                Some(Act::Split(beside)) => Some(beside),
                _ => None,
            };
            let mut sent = ui.ran(outcome, app);
            if let Some(beside) = split {
                sent.extend(super::normal::split(beside, ui, app, seen));
            }
            sent
        }
        Entered::Line(text) => {
            set(ui, &text);
            refreshed(ui, app)
        }
        Entered::Nothing => Vec::new(),
    }
}

fn set(ui: &mut Ui, text: &str) {
    ui.agent.command = Default::default();
    ui.agent.command.edit(&Edit::Insert(text.to_string()));
    ui.agent.offered = 0;
}

/// The listing the line's argument waits on, asked once a step.
fn refreshed(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some((step, command)) = line::refresh(app, &ui.agent.command.text()) else {
        ui.agent.refreshed = None;
        return Vec::new();
    };
    if ui.agent.refreshed == Some(step) {
        return Vec::new();
    }
    ui.agent.refreshed = Some(step);
    vec![command]
}
