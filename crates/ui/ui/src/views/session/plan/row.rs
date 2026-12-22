//! One step on a row of the grid: its box, its words or the field that edits them, who changed it.

use groove_types::{Author, Step, StepState};
use groove_ui_kit::base::style::Role;

use super::{Act, Planning};
use crate::grid::{Ground, Row, Span};
use crate::hit::Target;

/// `[x] words`, the field in their place while they are edited, who changed it at the end.
pub(crate) fn step<'a>(step: &'a Step, planning: Option<&'a Planning>, inset: usize) -> Row<'a> {
    let (id, words) = (step.id, inset + 4);
    let (boxed, role) = match step.state {
        StepState::Done => ("[x]", Role::Ok),
        StepState::Now => ("[›]", Role::Working),
        StepState::Open => ("[ ]", Role::Faint),
    };
    let mut row = Row::blank();
    row.to(inset)
        .push(Span::thin(boxed, role).on(Target::Plan(Act::Tick(id))));
    row.to(words);
    match planning.filter(|one| one.step == Some(id)) {
        Some(typing) => typed(&mut row, typing, words),
        None => {
            row.push(Span::thin(step.text.as_str(), worded(step.state)));
            row.end = vec![Span::thin(author(step.by), Role::Ghost)];
            row.hovered = Some(vec![
                Span::thin("edit", Role::Faint).on(Target::Plan(Act::Edit(id))),
                Span::gap(2),
                Span::thin("remove", Role::Faint).on(Target::Plan(Act::Remove(id))),
            ]);
        }
    }
    row.target = Some(Target::Plan(Act::Step(id)));
    row.enter = Some(Target::Plan(Act::Edit(id)));
    row.acts = vec![
        ('x', Target::Plan(Act::Tick(id))),
        ('e', Target::Plan(Act::Edit(id))),
        ('d', Target::Plan(Act::Remove(id))),
        ('J', Target::Plan(Act::Move(id, true))),
        ('K', Target::Plan(Act::Move(id, false))),
    ];
    row
}

/// The field's words from cell `at`, its caret where it stands, on the sunk ground.
pub(crate) fn typed<'a>(row: &mut Row<'a>, typing: &'a Planning, at: usize) {
    row.push(Span::thin(typing.field.text(), Role::Text));
    row.caret = Some(at + typing.field.before().chars().count());
    row.block = typing.field.normal();
    row.ground = Ground::Well;
}

fn worded(state: StepState) -> Role {
    match state {
        StepState::Done => Role::Faint,
        StepState::Now => Role::Working,
        StepState::Open => Role::Text,
    }
}

fn author(by: Author) -> &'static str {
    match by {
        Author::You => "you",
        Author::Agent => "agent",
        Author::Resume => "resume",
    }
}
