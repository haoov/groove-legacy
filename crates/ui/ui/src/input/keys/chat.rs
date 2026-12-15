//! NORMAL in the conversation: a row of its grid held and moved, its block folded, opened, copied or run.

use groove_controllers::{AppState, Command, workspace};
use groove_types::chat::{Chat, Entry};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::grid::walked;
use crate::views::session::agent_pane::grid::{self, Grid, Line, Sight};
use crate::views::session::agent_pane::rows::Row;
use crate::views::session::agent_pane::{edits, steps};

/// What a NORMAL key does to the conversation; `None` when it is not one of its own.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let grid = grid::of(chat(app), ui, hits.chat().cols);
    let sight = sight(grid.len(), hits, metrics);
    let scroll = ui.agent.scroll.min(sight.extent());
    let now = ui.agent.held.and_then(|one| grid.row_of(one));
    if let Normal::Fold | Normal::Open | Normal::Copy | Normal::Proposal(_) = act {
        let held = held(act, &grid, now?);
        return Some(on_held(held, ui, app, (hits, metrics)));
    }
    let (to, scroll) = walked(act, sight, || grid.heads(), (now, scroll))?;
    let held = grid.held(to);
    (ui.agent.held, ui.agent.scroll) = (held, scroll);
    Some(Vec::new())
}

fn chat(app: &AppState) -> Option<&Chat> {
    app.agent.chat(app.session.selected.as_ref()?)
}

fn sight(rows: usize, hits: &Hits, metrics: Metrics) -> Sight {
    Sight {
        rows,
        line: metrics.tokens().line,
        room: hits.chat().room.h,
    }
}

/// What space, enter, `y` or a proposal's key does to the row held.
enum Held {
    Copy(String),
    Reveal(Target),
    Toggle(String),
    Propose(Target),
    Nothing,
}

fn held(act: Normal, grid: &Grid, at: usize) -> Held {
    let Some((line, block)) = grid.line(at) else {
        return Held::Nothing;
    };
    let folds = match grid.blocks.shown[block] {
        Row::Entry {
            entry: Entry::Glance(glance),
            ..
        } => Some(steps::key(glance)),
        Row::Entry {
            entry: Entry::Subagent(sub),
            ..
        } => Some(sub.id.clone()),
        _ => None,
    };
    match (act, line, folds) {
        (Normal::Copy, line, _) => Held::Copy(line.text()),
        (Normal::Open, Line::File(edit), _) => Held::Reveal(edits::target(edit)),
        (Normal::Fold | Normal::Open, _, Some(id)) => Held::Toggle(id),
        (Normal::Proposal(act), Line::Proposal(one, ..), _) => {
            Held::Propose(Target::Proposed(one.id.clone(), act))
        }
        _ => Held::Nothing,
    }
}

fn on_held(
    held: Held,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    match held {
        Held::Copy(text) => vec![Command::Workspace(workspace::Command::CopyText { text })],
        Held::Reveal(Target::Edited { path, line }) => {
            crate::input::reveal::opened(ui, app, &path, line)
        }
        Held::Toggle(id) => {
            toggled(ui, app, (hits, metrics), &id);
            Vec::new()
        }
        Held::Propose(target) => {
            crate::input::pointer::proposed::acted(&target, ui, app, metrics).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// The block `id` opened or folded under its head, the rows over it kept where they stand.
pub(crate) fn toggled(ui: &mut Ui, app: &AppState, (hits, metrics): (&Hits, Metrics), id: &str) {
    let cols = hits.chat().cols;
    let before = grid::of(chat(app), ui, cols).len();
    let scroll = ui.agent.scroll.min(sight(before, hits, metrics).extent());
    let opened = &mut ui.agent.opened;
    match opened.iter().position(|one| one == id) {
        Some(at) => _ = opened.remove(at),
        None => opened.push(id.to_string()),
    }
    let after = grid::of(chat(app), ui, cols).len();
    let grown = after as f32 - before as f32;
    let sight = sight(after, hits, metrics);
    ui.agent.scroll = (scroll + grown * sight.line).clamp(0.0, sight.extent());
}
