//! NORMAL on FORGE: a row of the MR's grid held and moved, its section folded, its thread,
//! commit or finding answered with a key.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::grid::{Held, Sight, walked};
use crate::views::session::mr::activity::SHOWN;
use crate::views::session::mr::drawn::section::VERDICTS;
use crate::views::session::mr::grid::{self, Block, Grid, Line, Owner, Section, acts};
use crate::views::session::mr::{ACTIVITY, MR, MrAct, REVIEW, ended};

/// What a NORMAL key does on FORGE; `None` when it is not one of its own.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let grid = grid::of(app, ui, seen.0.forge().cols);
    let sight = Sight {
        rows: grid.len(),
        line: seen.1.tokens().line,
        room: seen.0.forge().room.h,
    };
    let scroll = ended(sight, ui.session.mr);
    let now = ui.session.forge.held.and_then(|one| grid.row_of(one));
    match act {
        Normal::Copy => {
            let text = grid.line(now?)?.0.text();
            let copy = workspace::Command::CopyText { text };
            return Some(vec![Command::Workspace(copy)]);
        }
        Normal::Fold | Normal::Open | Normal::Act(_) => {
            let (target, held) = target(act, &grid, now?)?;
            let sent = crate::input::pointer::pressed(target, ui, app, seen);
            ui.session.forge.held = held.or(ui.session.forge.held);
            return Some(sent);
        }
        Normal::Left | Normal::Right => {
            let Line::Section(section) = grid.line(now?)?.0.line else {
                return None;
            };
            let target = tabbed(section, act == Normal::Right)?;
            return Some(crate::input::pointer::pressed(target, ui, app, seen));
        }
        _ => {}
    }
    let (to, scroll) = walked(act, sight, || grid.heads(), (now, scroll))?;
    let held = grid.held(to);
    ui.session.forge.held = held;
    ui.session.mr = sight.extent() - scroll;
    Some(Vec::new())
}

/// What the key clicks on the row held, and the row a fold leaves held: its section's rule.
fn target(act: Normal, grid: &Grid, at: usize) -> Option<(Target, Option<Held>)> {
    let (row, block) = grid.line(at)?;
    let clicked = |act| Some((Target::MrAct(act), None));
    match (act, row.owner) {
        (Normal::Act(key), owner) => {
            clicked(acts(owner).into_iter().find(|one| one.key == key)?.act)
        }
        (Normal::Open, Owner::Commit(sha)) => Some((Target::Commit(sha.to_string()), None)),
        (Normal::Open, Owner::Thread(..) | Owner::Finding(..)) => {
            clicked(acts(row.owner).into_iter().find(|one| one.key == 'o')?.act)
        }
        (Normal::Fold | Normal::Open, _) => {
            let (key, rule) = section(&grid.blocks.blocks, block)?;
            Some((Target::CardFold(key.to_string()), Some((rule, 0))))
        }
        _ => None,
    }
}

/// The section block `at` stands in: the key its fold is kept under, and its rule's block.
fn section(blocks: &[Block], at: usize) -> Option<(&'static str, usize)> {
    (0..=at).rev().find_map(|one| match blocks[one] {
        Block::Mr(..) => Some((MR, one)),
        Block::Review(..) => Some((REVIEW, one)),
        Block::Activity(..) => Some((ACTIVITY, one)),
        _ => None,
    })
}

/// The tab beside the one chosen on a rule row, `right` or left, held at either end.
fn tabbed(section: Section, right: bool) -> Option<Target> {
    let step = |at: usize| match right {
        true => (at + 1).min(2),
        false => at.saturating_sub(1),
    };
    match section {
        Section::Activity(_, shown, ..) => {
            let at = SHOWN.iter().position(|one| *one == shown)?;
            Some(Target::ActivityShown(SHOWN[step(at)]))
        }
        Section::Review(Some(draft), _) => {
            let at = VERDICTS.iter().position(|(_, one)| *one == draft.verdict)?;
            Some(Target::MrAct(MrAct::Verdict(VERDICTS[step(at)].1)))
        }
        _ => None,
    }
}
