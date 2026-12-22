//! A click on the session's plan: a box ticked, a step edited or removed, one added, RESUME undone.

use groove_controllers::{AppState, Command, plan};
use groove_types::{Op, StepState};

use crate::hit::{Hits, Target};
use crate::views::session::plan::{Act, Planning};
use crate::{Focus, Held, Ui};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::CLICK_SLOP;

pub(super) fn acted(target: &Target, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    let Target::Plan(act) = target else {
        return None;
    };
    let Some(open) = app.session.selected() else {
        return Some(Vec::new());
    };
    let session = open.session.id.clone();
    let state = |id: u32| {
        open.plan
            .steps
            .iter()
            .find(|one| one.id == id)
            .map(|one| one.state)
    };
    let ops = match *act {
        Act::Tick(id) if state(id) == Some(StepState::Done) => vec![Op::Untick(id)],
        Act::Tick(id) => vec![Op::Tick(id)],
        Act::Remove(id) => vec![Op::Remove(id)],
        Act::Undo => return Some(vec![Command::Plan(plan::Command::Undo { session })]),
        Act::Step(id) if ui.clicked.is_some_and(|click| click.count >= 2) && on_card(ui) => {
            return Some(editing(ui, app, Some(id)));
        }
        Act::Step(_) => return Some(Vec::new()),
        Act::Edit(id) => return Some(editing(ui, app, Some(id))),
        Act::Add => return Some(editing(ui, app, None)),
        Act::Move(id, down) => match moved(&open.plan.steps, id, down) {
            ops if ops.is_empty() => return Some(Vec::new()),
            ops => ops,
        },
    };
    Some(vec![Command::Plan(plan::Command::Change { session, ops })])
}

/// The field opened on a step's words, or empty for a new step; it takes the keys.
fn editing(ui: &mut Ui, app: &AppState, step: Option<u32>) -> Vec<Command> {
    let mut planning = Planning {
        step,
        ..Planning::default()
    };
    let words = app.session.selected().and_then(|open| {
        let found = open.plan.steps.iter().find(|one| Some(one.id) == step);
        found.map(|one| one.text.clone())
    });
    if let Some(words) = words {
        planning.field.set(&words);
    }
    *ui.session.planning = Some(planning);
    ui.focus = Focus::Middle;
    Vec::new()
}

fn on_card(ui: &Ui) -> bool {
    ui.session.view == crate::views::session::View::Overview
}

/// A press on a step takes hold of it.
pub(super) fn takes(ui: &mut Ui, id: u32, from: f32) {
    ui.held = Some(Held::Step { id, from });
    ui.session.step_drop = None;
}

/// The carried step lands between the rows nearest the pointer, once it has left the press.
pub(super) fn carried(y: f32, ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    let Some(Held::Step { from, .. }) = &ui.held else {
        return;
    };
    if ui.session.step_drop.is_none() && (y - *from).abs() <= CLICK_SLOP * metrics.scale {
        return;
    }
    let Some(open) = app.session.selected() else {
        return;
    };
    let edges = open.plan.steps.iter().enumerate().filter_map(|(at, step)| {
        let row = hits.rect_of(&Target::Plan(Act::Step(step.id)))?;
        Some([(at, row.y), (at + 1, row.bottom())])
    });
    let nearest = edges
        .flatten()
        .min_by(|(_, one), (_, two)| (one - y).abs().total_cmp(&(two - y).abs()));
    ui.session.step_drop = nearest.map(|(at, _)| at);
}

/// The drag let go: the step moved before the one it landed on, or to the end.
pub(super) fn dropped(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(at) = ui.session.step_drop.take() else {
        return Vec::new();
    };
    let (Some(Held::Step { id, .. }), Some(open)) = (&ui.held, app.session.selected()) else {
        return Vec::new();
    };
    let steps = &open.plan.steps;
    let Some(was) = steps.iter().position(|one| one.id == *id) else {
        return Vec::new();
    };
    if at == was || at == was + 1 {
        return Vec::new();
    }
    let before = steps.get(at).map(|one| one.id);
    let session = open.session.id.clone();
    let ops = vec![Op::Move { id: *id, before }];
    vec![Command::Plan(plan::Command::Change { session, ops })]
}

/// Step `id` moved one place `down` or up; nothing at either end.
fn moved(steps: &[groove_types::Step], id: u32, down: bool) -> Vec<Op> {
    let Some(was) = steps.iter().position(|one| one.id == id) else {
        return Vec::new();
    };
    let before = match down {
        true if was + 1 < steps.len() => steps.get(was + 2).map(|one| one.id),
        false if was > 0 => Some(steps[was - 1].id),
        _ => return Vec::new(),
    };
    vec![Op::Move { id, before }]
}
