//! The PLAN card: RESUME's summary over the session's steps, which the user ticks, adds and edits.

use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::{Author, Plan};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::from_top;
use groove_ui_kit::text::{Label, rows, since, wrapped};
use groove_ui_kit::widgets::{Button, Origin, Pane, cap, flat_row, fold, input_at, meter};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::plan::{self, Act, Planning};

pub(super) const KEY: &str = "plan";

const ASK: &str =
    "A click on UPDATE asks the agent where the session stands and to update the plan.";

/// How tall the card stands `wide` across, its body only while `shown`.
pub(crate) fn height(ctx: &mut Ctx, open: &Open, wide: f32, shown: bool) -> f32 {
    let (bar, row, line, md) = (
        ctx.tokens.bar,
        ctx.tokens.row,
        ctx.tokens.line,
        ctx.tokens.md,
    );
    if !shown {
        return bar;
    }
    let style = ctx.styles.body(Role::Text);
    let summary = match &open.plan.summary {
        Some(one) => rows(ctx, &one.text, &style, wide - md * 2.0) as f32 * line + row,
        None => row,
    };
    let steps = (open.plan.steps.len() + 1) as f32 * row;
    bar + md + summary + md + ctx.tokens.sm + steps + md
}

pub(crate) fn draw(
    ctx: &mut Ctx,
    open: &Open,
    (planning, drop): (Option<&Planning>, Option<usize>),
    (rect, shown): (Rect, bool),
) {
    let paned = Pane::new()
        .origin(Origin::Agent)
        .headed(shown)
        .draw(ctx, rect);
    headed(ctx, paned.head.unwrap_or_default(), open, shown);
    if !shown {
        return;
    }
    let md = ctx.tokens.md;
    let mut room = paned.room.pad(Edges::all(md));
    summed(ctx, &mut room, &open.plan);
    from_top(&mut room, md, 0.0);
    let gauge = from_top(&mut room, ctx.tokens.sm, 0.0).pad(Edges::across(md, md));
    meter(ctx, gauge, plan::share(&open.plan), Role::Working);
    let room = room.pad(Edges::across(-md, -md));
    steps(ctx, room, &open.plan, planning);
    if let Some(at) = drop {
        landing(ctx, room, (at, open.plan.steps.len()));
    }
}

/// The fold, `PLAN`, how far it went and who changed it last, then `+ ADD` and `UPDATE`.
fn headed(ctx: &mut Ctx, top: Rect, open: &Open, shown: bool) {
    flat_row(ctx, top, Target::CardFold(KEY.to_string()), false);
    let (gap, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = top.pad(Edges::across(md, md));
    fold(ctx, &mut room, shown, Role::Faint);
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    let ask = Target::Resume(open.session.id.clone());
    Button::new("UPDATE", ask, Role::Accent, tint)
        .edged(edge)
        .right(ctx, &mut room, gap);
    let raised = ctx.styles.panel_head();
    let add = Target::Plan(Act::Add);
    Button::new("+ ADD", add, Role::Muted, raised).right(ctx, &mut room, gap);
    if open.resuming {
        Label::new("writing…", ctx.styles.log(Role::Accent)).right(ctx, &mut room, md);
    }
    cap(ctx, &mut room, "plan", Role::Accent);
    let said = state(ctx, &open.plan);
    Label::new(&said, ctx.styles.log(Role::Ghost)).draw(ctx, room);
}

/// `· 4 of 9 · edited by the agent 1m ago`, as much of it as there is.
fn state(ctx: &Ctx, plan: &Plan) -> String {
    let mut out = String::new();
    if let Some(progress) = plan::progress(plan) {
        out.push_str(&format!("· {progress}"));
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

/// The summary wrapped, then when it was written and what RESUME changed, with UNDO.
fn summed(ctx: &mut Ctx, room: &mut Rect, plan: &Plan) {
    let (row, line) = (ctx.tokens.row, ctx.tokens.line);
    let Some(summary) = &plan.summary else {
        let at = from_top(room, row, 0.0);
        Label::new(ASK, ctx.styles.body(Role::Faint)).draw(ctx, at);
        return;
    };
    let style = ctx.styles.body(Role::Text);
    for one in wrapped(ctx, &summary.text, &style, room.w) {
        let at = from_top(room, line, 0.0);
        Label::new(&one, style).draw(ctx, at);
    }
    let mut meta = from_top(room, row, 0.0);
    let turns = summary.turns.map(|one| format!(" · from {one} turns"));
    let age = since(summary.written_at.age_at(ctx.now));
    let mut said = format!(
        "summed up by the agent · {age}{}",
        turns.unwrap_or_default()
    );
    if let Some((ticked, added)) = plan.resumed() {
        said.push_str(&format!(" · plan ✓{ticked} +{added}"));
        let raised = ctx.styles.panel_head();
        Button::new("UNDO", Target::Plan(Act::Undo), Role::Muted, raised)
            .right(ctx, &mut meta, 0.0);
    }
    Label::new(&said, ctx.styles.log(Role::Ghost)).draw(ctx, meta);
}

/// The rule where a carried step would land, between the rows it moves between.
fn landing(ctx: &mut Ctx, room: Rect, (at, count): (usize, usize)) {
    let (row, thick) = (ctx.tokens.row, ctx.tokens.hairline * 2.0);
    let top = row * at.min(count) as f32 - thick / 2.0;
    let rule = groove_ui_kit::shape::band(room, top, thick);
    let solid = groove_ui_kit::base::ground::Ground::Solid(Role::Working);
    groove_ui_kit::shape::ground(ctx, rule, solid);
}

/// Each step on its row, then the field a new one is typed in, or the row that adds one.
fn steps(ctx: &mut Ctx, mut room: Rect, plan: &Plan, planning: Option<&Planning>) {
    let row = ctx.tokens.row;
    for step in &plan.steps {
        let line = from_top(&mut room, row, 0.0);
        plan::row(ctx, line, step, (planning, true));
    }
    let line = from_top(&mut room, row, 0.0);
    let md = ctx.tokens.md;
    match planning.filter(|one| one.step.is_none()) {
        Some(typing) => {
            let at = line.pad(Edges::across(md, md));
            input_at(ctx, at, "+ ", (typing.field.text(), typing.field.before()));
        }
        None => {
            flat_row(ctx, line, Target::Plan(Act::Add), false);
            let at = line.pad(Edges::across(md, md));
            Label::new("+ Add a step", ctx.styles.body(Role::Ghost)).draw(ctx, at);
        }
    }
}
