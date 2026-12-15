//! NORMAL on the Overview: a row of its grid held and moved, a section folded, a step acted on.

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command, plan, workspace};
use groove_types::{Op, WorktreeId};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::grid::{Held, Sight, walked};
use crate::views::session::View;
use crate::views::session::overview::grid::{self, Grid, Owner, PLAN};
use crate::views::session::plan::Act;

/// What a NORMAL key does on the Overview; `None` when it is not one of its own.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let open = app.session.selected()?;
    let grid = grid::of(app, ui, open, seen.0.overview().cols);
    let sight = Sight {
        rows: grid.len(),
        line: seen.1.tokens().line,
        room: seen.0.overview().room.h,
    };
    let scroll = sight.ended(ui.session.overview);
    let now = ui.session.overview_ui.held.and_then(|one| grid.row_of(one));
    match act {
        Normal::Copy => {
            let text = grid.line(now?)?.0.text();
            return Some(vec![Command::Workspace(workspace::Command::CopyText {
                text,
            })]);
        }
        Normal::Act(key @ ('J' | 'K')) => return Some(moved(open, &grid, now?, key == 'J')),
        Normal::Open if let Some((id, view)) = worktree(app, open, &grid, now) => {
            drop(grid);
            let sent = crate::input::pointer::pressed(Target::Worktree(id), ui, app, seen);
            ui.session.pick(view);
            return Some(sent);
        }
        Normal::Fold | Normal::Open | Normal::Act(_) => {
            let (target, held) = target(act, &grid, now)?;
            drop(grid);
            let sent = crate::input::pointer::pressed(target, ui, app, seen);
            ui.session.overview_ui.held = held.or(ui.session.overview_ui.held);
            return Some(sent);
        }
        _ => {}
    }
    let (to, scroll) = walked(act, sight, || grid.heads(), (now, scroll))?;
    let held = grid.held(to);
    drop(grid);
    ui.session.overview_ui.held = held;
    ui.session.overview = sight.extent() - scroll;
    Some(Vec::new())
}

/// What the key clicks on the row held, and the row a fold leaves held: its section's rule.
fn target(act: Normal, grid: &Grid, at: Option<usize>) -> Option<(Target, Option<Held>)> {
    let plan = |act| Some((Target::Plan(act), None));
    if act == Normal::Act('a') {
        return plan(Act::Add);
    }
    let (row, block) = grid.line(at?)?;
    match (act, row.owner) {
        (Normal::Act('x'), Owner::Step(step)) => plan(Act::Tick(step.id)),
        (Normal::Act('e') | Normal::Open, Owner::Step(step)) => plan(Act::Edit(step.id)),
        (Normal::Act('d'), Owner::Step(step)) => plan(Act::Remove(step.id)),
        (Normal::Open, Owner::Add) => plan(Act::Add),
        (Normal::Open, Owner::Head(Some(url))) => Some((Target::TaskPage(url.to_string()), None)),
        (Normal::Fold | Normal::Open, owner) => {
            let key = match owner {
                Owner::Section(key) => key,
                Owner::Plan | Owner::Step(_) | Owner::Add => PLAN,
                Owner::Worktree(one) => one.repo.as_str(),
                _ => return None,
            };
            Some((Target::CardFold(key.to_string()), Some((block, 0))))
        }
        _ => None,
    }
}

/// The held worktree, and the view it opens on: FORGE with an MR, else DIFF.
fn worktree(
    app: &AppState,
    open: &Open,
    grid: &Grid,
    at: Option<usize>,
) -> Option<(WorktreeId, View)> {
    let Owner::Worktree(one) = grid.line(at?)?.0.owner else {
        return None;
    };
    let delivery = app.delivery.row(&one.id, open.status_of(&one.id));
    let view = if delivery.mr.is_some() {
        View::Forge
    } else {
        View::Diff
    };
    Some((one.id.clone(), view))
}

/// The held step moved one place `down` or up; nothing at either end.
fn moved(open: &Open, grid: &Grid, at: usize, down: bool) -> Vec<Command> {
    let Some((row, _)) = grid.line(at) else {
        return Vec::new();
    };
    let Owner::Step(step) = row.owner else {
        return Vec::new();
    };
    let steps = &open.plan.steps;
    let Some(was) = steps.iter().position(|one| one.id == step.id) else {
        return Vec::new();
    };
    let before = match down {
        true if was + 1 < steps.len() => steps.get(was + 2).map(|one| one.id),
        false if was > 0 => Some(steps[was - 1].id),
        _ => return Vec::new(),
    };
    let session = open.session.id.clone();
    let ops = vec![Op::Move {
        id: step.id,
        before,
    }];
    vec![Command::Plan(plan::Command::Change { session, ops })]
}
