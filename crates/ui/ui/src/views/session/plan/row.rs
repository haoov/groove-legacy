//! One step on a line: its box, its words or the field that edits them, who changed it.

use groove_gfx::{Edges, Rect};
use groove_types::{Author, Step, StepState};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, flat_row, input_at};

use super::{Act, Planning};
use crate::ctx::Ctx;
use crate::hit::Target;

/// The step across `line`; its edit and remove buttons under the pointer when `full`.
pub(crate) fn row(
    ctx: &mut Ctx,
    line: Rect,
    step: &Step,
    (planning, full): (Option<&Planning>, bool),
) {
    let id = step.id;
    flat_row(ctx, line, Target::Plan(Act::Step(id)), false);
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = line.pad(Edges::across(md, md));
    let (mark, role) = match step.state {
        StepState::Done => (Mark::Ticked, Role::Ok),
        StepState::Now => (Mark::Unticked, Role::Working),
        StepState::Open => (Mark::Unticked, Role::Faint),
    };
    Button::icon(mark, 0, Target::Plan(Act::Tick(id)), role).left(ctx, &mut room, sm);
    let mine = |act: Act| matches!(act, Act::Step(i) | Act::Tick(i) | Act::Edit(i) | Act::Remove(i) if i == id);
    let over = ctx
        .hover()
        .is_some_and(|one| matches!(one, Target::Plan(act) if mine(*act)));
    if full && !over {
        let by = author(step.by);
        Label::new(by, ctx.styles.log(Role::Ghost)).right(ctx, &mut room, md);
    }
    match planning.filter(|one| one.step == Some(id)) {
        Some(typing) => input_at(ctx, room, "", (typing.field.text(), typing.field.before())),
        None => titled(ctx, room, step, full && over),
    }
}

/// The step's words, then its edit and remove buttons right after them while `acts`.
fn titled(ctx: &mut Ctx, mut room: Rect, step: &Step, acts: bool) {
    let (id, sm) = (step.id, ctx.tokens.sm);
    let edit = Button::icon(Mark::Edit, 0, Target::Plan(Act::Edit(id)), Role::Faint);
    let remove = Button::icon(Mark::Close, 0, Target::Plan(Act::Remove(id)), Role::Faint);
    let kept = match acts {
        true => edit.width(ctx) + remove.width(ctx) + sm * 2.0,
        false => 0.0,
    };
    let label = Label::new(&step.text, ctx.styles.body(words(step.state)));
    let wide = label.width(ctx).min((room.w - kept).max(0.0));
    let [at, _, rest] = row_in(room, [Spec::wide(wide), Spec::wide(sm), Spec::fill()]);
    label.draw(ctx, at);
    room = rest;
    if acts {
        edit.left(ctx, &mut room, sm);
        remove.left(ctx, &mut room, sm);
    }
}

fn words(state: StepState) -> Role {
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
