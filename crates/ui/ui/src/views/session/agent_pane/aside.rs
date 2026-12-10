//! The agent's sidebar: its model, what it uses, the agents it sent, and the session's plan.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, stack};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::glass_hoverable;

use super::{model, subagent};
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::widgets::cap;

/// The sidebar's body from the top of `room`: the model, the gauges, the agents sent, the plan.
pub fn body(ctx: &mut Ctx, app: &AppState, room: &mut Rect) {
    let Some(session) = app.session.selected.as_ref() else {
        return;
    };
    agent(ctx, app, session, room);
    if let Some(open) = app.session.get(session) {
        planned(ctx, &open.plan, room);
    }
}

fn agent(ctx: &mut Ctx, app: &AppState, session: &groove_types::SessionId, room: &mut Rect) {
    let Some(agent) = app.agent.agent(session) else {
        return;
    };
    let read = model::Read::of(app, session);
    let (chat, gauges) = (read.chat, model::gauges(read, agent, ctx.now));
    let (row, xs) = (ctx.tokens.row, ctx.tokens.xs);
    let [line, _, rest] = column_in(*room, [Spec::tall(row), Spec::tall(xs), Spec::fill()]);
    *room = rest;
    glass_hoverable(ctx, line, Target::ModelButton);
    let mut line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    cap(ctx, &mut line, "model", Role::Ghost);
    let named = model::named(app).unwrap_or_else(|| "—".into());
    Label::new(&named, ctx.styles.body(Role::Text)).draw(ctx, line);
    let side = Edges::across(ctx.tokens.md, ctx.tokens.md);
    if !gauges.is_empty() {
        heading(ctx, room, "usage");
    }
    let (laid, rest) = stack(*room, &vec![Spec::tall(row * 2.0); gauges.len()]);
    *room = rest;
    for (one, at) in gauges.iter().zip(laid) {
        model::gauge(ctx, at.pad(side), one);
    }
    let sent = subagent::docked(chat);
    if !sent.is_empty() {
        heading(ctx, room, "agents");
    }
    let (laid, rest) = stack(*room, &vec![Spec::tall(row); sent.len()]);
    *room = rest;
    for (one, line) in sent.into_iter().zip(laid) {
        let mut line = line.pad(side);
        glass_hoverable(ctx, line, Target::Subagent(one.id.clone()));
        let (word, role) = subagent::state(one.state);
        groove_ui_kit::widgets::cap_right(ctx, &mut line, word, role);
        let said = format!("{} · {}", one.kind, one.task);
        Label::new(&said, ctx.styles.body(Role::Text)).draw(ctx, line);
    }
}

/// The plan's progress, then the step at work and the open ones; the done ones counted.
fn planned(ctx: &mut Ctx, plan: &groove_types::Plan, room: &mut Rect) {
    let Some(progress) = crate::views::session::plan::progress(plan) else {
        return;
    };
    heading(ctx, room, &format!("plan · {progress}"));
    let (md, row, xs) = (ctx.tokens.md, ctx.tokens.row, ctx.tokens.xs);
    let [gauge, _, rest] = column_in(
        *room,
        [Spec::tall(ctx.tokens.sm), Spec::tall(xs), Spec::fill()],
    );
    *room = rest;
    let gauge = gauge.pad(Edges::across(md, md));
    let share = crate::views::session::plan::share(plan);
    groove_ui_kit::widgets::meter(ctx, gauge, share, Role::Working);
    let steps = crate::views::session::plan::ahead(plan);
    let (open, done): (Vec<_>, Vec<_>) = steps
        .into_iter()
        .partition(|one| one.state != groove_types::StepState::Done);
    let (laid, rest) = stack(*room, &vec![Spec::tall(row); open.len()]);
    *room = rest;
    for (step, line) in open.into_iter().zip(laid) {
        crate::views::session::plan::row(ctx, line, step, (None, false));
    }
    if !done.is_empty() {
        let [line, rest] = column_in(*room, [Spec::tall(row), Spec::fill()]);
        *room = rest;
        let line = line.pad(Edges::across(md, md));
        let said = format!("{} done", done.len());
        Label::new(&said, ctx.styles.log(Role::Ghost)).draw(ctx, line);
    }
}

fn heading(ctx: &mut Ctx, room: &mut Rect, word: &str) {
    let (row, xs) = (ctx.tokens.row, ctx.tokens.xs);
    let [line, _, rest] = column_in(*room, [Spec::tall(row), Spec::tall(xs), Spec::fill()]);
    *room = rest;
    let mut line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    cap(ctx, &mut line, word, Role::Ghost);
}
