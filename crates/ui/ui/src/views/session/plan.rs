//! A session's plan as the views draw it: the step rows the card and the agent's sidebar share.

mod row;

use groove_types::{Plan, StepState};
use groove_ui_kit::widgets::Field;

pub(crate) use row::{step, typed};

/// What a click on the plan asks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// A step's box: ticked, or open again.
    Tick(u32),
    /// A step's row; a double click edits its words.
    Step(u32),
    Edit(u32),
    Remove(u32),
    Add,
    Undo,
    /// A step moved one place, down or up.
    Move(u32, bool),
}

/// A step's words being typed: a new step without an id.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Planning {
    pub step: Option<u32>,
    pub field: Field,
}

/// `4 of 9`, or nothing on a plan with no steps.
pub(crate) fn progress(plan: &Plan) -> Option<String> {
    let (done, all) = plan.progress();
    (all > 0).then(|| format!("{done} of {all}"))
}

/// The share of the steps done, for the meters.
pub(crate) fn share(plan: &Plan) -> f32 {
    let (done, all) = plan.progress();
    match all {
        0 => 0.0,
        all => done as f32 / all as f32,
    }
}

/// The step at work, then the open ones, then the done ones: the order the sidebar lists them.
pub(crate) fn ahead(plan: &Plan) -> Vec<&groove_types::Step> {
    let rank = |state: StepState| match state {
        StepState::Now => 0,
        StepState::Open => 1,
        StepState::Done => 2,
    };
    let mut steps: Vec<_> = plan.steps.iter().collect();
    steps.sort_by_key(|one| rank(one.state));
    steps
}
