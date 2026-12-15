//! The plan's rows: its rule, RESUME's summary, the meter, a row each step, the row that adds one.

use groove_ui_kit::base::style::Role;

use super::{Line, Out, Owner, PLAN, Rule};

/// What `PLAN` asks before RESUME has summed the session up.
pub(crate) const ASK: &str =
    "UPDATE asks the agent where the session stands and to update the plan.";

pub(super) fn rows(out: &mut Out, open: bool) {
    out.push(Line::Rule(Rule::Plan(open)), Owner::Section(PLAN));
    if !open {
        out.push(Line::Blank, Owner::Nothing);
        return;
    }
    let seen = out.seen;
    match &seen.open.plan.summary {
        Some(one) => {
            out.prose(&one.text, Role::Text, Owner::Plan);
            out.push(Line::Summed, Owner::Plan);
        }
        None => out.push(Line::Words(ASK.into(), Role::Faint), Owner::Plan),
    }
    out.push(Line::Meter, Owner::Plan);
    let steps = &seen.open.plan.steps;
    let last = steps.len().saturating_sub(1);
    for (at, step) in steps.iter().enumerate() {
        let above = seen.drop == Some(at);
        let below = at == last && seen.drop == Some(steps.len());
        let line = Line::Step(step, seen.planning, (above, below));
        out.push(line, Owner::Step(step));
    }
    let adding = seen.planning.filter(|one| one.step.is_none());
    out.push(Line::Add(adding), Owner::Add);
    out.push(Line::Blank, Owner::Nothing);
}
