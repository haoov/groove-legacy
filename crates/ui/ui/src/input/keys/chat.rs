//! NORMAL in the conversation: a row of its grid held and moved, its block folded, opened, copied or run.

use groove_controllers::{AppState, Command, workspace};
use groove_types::chat::{Chat, Entry};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::session::agent_pane::grid::{Grid, Line, Sight};
use crate::views::session::agent_pane::rows::Row;
use crate::views::session::agent_pane::{edits, steps};

/// What a NORMAL key does to the conversation; `None` when it is not one of its own.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let grid = Grid::of(chat(app), ui, hits.chat().cols);
    let last = grid.len().checked_sub(1)?;
    let sight = sight(grid.len(), hits, metrics);
    let scroll = ui.agent.scroll.min(sight.extent());
    let now = ui.agent.held.and_then(|one| grid.row_of(one));
    let (to, scroll) = match act {
        Normal::Down | Normal::Up => {
            let to = stepped(now, sight.seen(scroll), last, act == Normal::Down);
            (to, sight.showing(to, scroll))
        }
        Normal::HalfDown | Normal::HalfUp => {
            let from = now.unwrap_or_else(|| stepped(None, sight.seen(scroll), last, true));
            halved(sight, (from, scroll), last, act == Normal::HalfDown)
        }
        Normal::Top => (0, sight.extent()),
        Normal::Bottom => (last, 0.0),
        Normal::TurnBack | Normal::TurnOn => {
            let Some(to) = turned(&grid, now.unwrap_or(last), act == Normal::TurnOn) else {
                return Some(Vec::new());
            };
            (to, sight.topped(to))
        }
        Normal::Fold | Normal::Open | Normal::Copy | Normal::Proposal(_) => {
            let held = held(act, &grid, now?);
            return Some(on_held(held, ui, app, (hits, metrics)));
        }
        _ => return None,
    };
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

/// The row under or over the one held; the last in sight when none is.
fn stepped(now: Option<usize>, seen: std::ops::Range<usize>, last: usize, down: bool) -> usize {
    match now {
        None => seen.end.saturating_sub(1).min(last),
        Some(at) if down => (at + 1).min(last),
        Some(at) => at.saturating_sub(1),
    }
}

/// Half the room on: the row held moves as far as the column, which keeps it in sight.
fn halved(sight: Sight, (from, scroll): (usize, f32), last: usize, down: bool) -> (usize, f32) {
    let half = ((sight.room / sight.line / 2.0).floor() as usize).max(1);
    let (to, scroll) = match down {
        true => ((from + half).min(last), scroll - half as f32 * sight.line),
        false => (from.saturating_sub(half), scroll + half as f32 * sight.line),
    };
    (to, sight.showing(to, scroll.clamp(0.0, sight.extent())))
}

/// The rule of the turn after the row `now`, or of the turn it stands in or before.
fn turned(grid: &Grid, now: usize, on: bool) -> Option<usize> {
    let heads = grid.heads();
    match on {
        true => heads.into_iter().find(|at| *at > now),
        false => Some(heads.into_iter().rev().find(|at| *at < now).unwrap_or(0)),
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
    let folds = match grid.blocks[block] {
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
    let before = Grid::of(chat(app), ui, cols).len();
    let scroll = ui.agent.scroll.min(sight(before, hits, metrics).extent());
    let opened = &mut ui.agent.opened;
    match opened.iter().position(|one| one == id) {
        Some(at) => _ = opened.remove(at),
        None => opened.push(id.to_string()),
    }
    let after = Grid::of(chat(app), ui, cols).len();
    let grown = after as f32 - before as f32;
    let sight = sight(after, hits, metrics);
    ui.agent.scroll = (scroll + grown * sight.line).clamp(0.0, sight.extent());
}
