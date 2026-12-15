//! The plan's rows: what its rule acts on, the summary's line, the meter, a step, the row that adds.

use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::{Author, Plan, Step, StepState};
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{band, ground};
use groove_ui_kit::text::since;
use groove_ui_kit::widgets::{flat_row, input_at};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::{Piece, pieces, put};
use crate::views::session::agent_pane::parts::{after, cell, cut};
use crate::views::session::overview::grid::INSET;
use crate::views::session::plan::{self, Act, Planning};

/// Where a step's words start: past the inset and its box.
const WORDS: usize = INSET + 4;

/// `writing…`, `+ add` and `update` at the rule's end.
pub(super) fn acts(open: &Open) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    if open.resuming {
        out.push(("writing…  ".into(), Role::Accent, None));
    }
    out.push(("+ add".into(), Role::Muted, Some(Target::Plan(Act::Add))));
    out.push(("  ".into(), Role::Faint, None));
    let ask = Target::Resume(open.session.id.clone());
    out.push(("update".into(), Role::Accent, Some(ask)));
    out
}

/// ` · 4 of 9 · edited by the agent 1m ago`, as much of it as there is.
pub(super) fn state(ctx: &Ctx, plan: &Plan) -> String {
    let mut out = String::new();
    if let Some(progress) = plan::progress(plan) {
        out.push_str(&format!(" · {progress}"));
    }
    if let Some((by, at)) = plan.edited {
        let who = match by {
            Author::You => "you",
            other => other.label(),
        };
        out.push_str(&format!(" · edited by {who} {}", since(at.age_at(ctx.now))));
    }
    out
}

/// When the summary was written and from how many turns, what RESUME changed, then `undo`.
pub(super) fn summed(ctx: &mut Ctx, line: Rect, plan: &Plan) {
    let Some(summary) = &plan.summary else {
        return;
    };
    let turns = summary.turns.map(|one| format!(" · from {one} turns"));
    let age = since(summary.written_at.age_at(ctx.now));
    let mut said = format!(
        "summed up by the agent · {age}{}",
        turns.unwrap_or_default()
    );
    if let Some((ticked, added)) = plan.resumed() {
        said.push_str(&format!(" · plan ✓{ticked} +{added}"));
        let cols = (line.w / cell(ctx)) as usize;
        let undo = vec![("undo".into(), Role::Muted, Some(Target::Plan(Act::Undo)))];
        pieces(ctx, line, cols.saturating_sub(4), undo);
    }
    let room = after(ctx, line, INSET);
    cut(ctx, room, &said, Role::Ghost);
}

/// `━━━━────`: the share of the steps done.
pub(super) fn meter(ctx: &mut Ctx, line: Rect, plan: &Plan) {
    let cols = ((line.w / cell(ctx)) as usize).saturating_sub(INSET);
    let done = (plan::share(plan) * cols as f32).round() as usize;
    put(
        ctx,
        line,
        (INSET, &"━".repeat(done)),
        (Role::Working, false),
    );
    let rest = "─".repeat(cols - done.min(cols));
    put(ctx, line, (INSET + done, &rest), (Role::Ghost, false));
}

/// `[x] words`, the field in their place while they are edited, who changed it at the end.
pub(super) fn step(
    ctx: &mut Ctx,
    line: Rect,
    (step, planning): (&Step, Option<&Planning>),
    (above, below): (bool, bool),
) {
    let id = step.id;
    flat_row(ctx, line, Target::Plan(Act::Step(id)), false);
    let (boxed, role) = match step.state {
        StepState::Done => ("[x]", Role::Ok),
        StepState::Now => ("[›]", Role::Working),
        StepState::Open => ("[ ]", Role::Faint),
    };
    let tick = vec![(boxed.into(), role, Some(Target::Plan(Act::Tick(id))))];
    pieces(ctx, line, INSET, tick);
    let room = after(ctx, line, WORDS);
    match planning.filter(|one| one.step == Some(id)) {
        Some(typing) => input_at(ctx, room, "", (typing.field.text(), typing.field.before())),
        None => {
            cut(ctx, room, &step.text, words(step.state));
            ended(ctx, line, step);
        }
    }
    landing(ctx, line, (above, below));
}

/// `edit  remove` under the pointer, who changed the step otherwise.
fn ended(ctx: &mut Ctx, line: Rect, step: &Step) {
    let id = step.id;
    let mine = |act: Act| matches!(act, Act::Step(i) | Act::Tick(i) | Act::Edit(i) | Act::Remove(i) if i == id);
    let over = ctx
        .hover()
        .is_some_and(|one| matches!(one, Target::Plan(act) if mine(*act)));
    let end: Vec<Piece> = match over {
        true => vec![
            (
                "edit".into(),
                Role::Faint,
                Some(Target::Plan(Act::Edit(id))),
            ),
            ("  ".into(), Role::Faint, None),
            (
                "remove".into(),
                Role::Faint,
                Some(Target::Plan(Act::Remove(id))),
            ),
        ],
        false => vec![(author(step.by).into(), Role::Ghost, None)],
    };
    let wide: usize = end.iter().map(|(text, ..)| text.chars().count()).sum();
    let cols = (line.w / cell(ctx)) as usize;
    pieces(ctx, line, cols.saturating_sub(wide), end);
}

/// The rule where a carried step would land, over or under the row.
fn landing(ctx: &mut Ctx, line: Rect, (above, below): (bool, bool)) {
    let thick = ctx.tokens.hairline * 2.0;
    let solid = Ground::Solid(Role::Working);
    if above {
        ground(ctx, band(line, -thick / 2.0, thick), solid);
    }
    if below {
        ground(ctx, band(line, line.h - thick / 2.0, thick), solid);
    }
}

/// `+ add a step`, or the field a new one is typed in.
pub(super) fn add(ctx: &mut Ctx, line: Rect, planning: Option<&Planning>) {
    let room = after(ctx, line, INSET);
    match planning {
        Some(typing) => input_at(
            ctx,
            room,
            "+ ",
            (typing.field.text(), typing.field.before()),
        ),
        None => {
            flat_row(ctx, line, Target::Plan(Act::Add), false);
            cut(ctx, room, "+ add a step", Role::Ghost);
        }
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
