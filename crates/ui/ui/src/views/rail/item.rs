use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::{AgentStatus, Ask, AttentionClass, SessionId};

use super::kind;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::shape::{from_left, from_right, from_top, ground, square};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::flat_row;
use groove_ui_kit::widgets::fold;

/// What a row says of its children: none, shown under it, or folded into it with how many work.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kids {
    None,
    Open,
    Folded(usize, usize),
}

/// `open`'s children as its row shows them, folded while `parents` holds it.
pub(crate) fn kids_of(app: &AppState, parents: &[SessionId], open: &Open) -> Kids {
    let id = &open.session.id;
    let children = app.session.children_of(id);
    if children.is_empty() {
        return Kids::None;
    }
    if !parents.contains(id) {
        return Kids::Open;
    }
    let working = children
        .iter()
        .filter(|one| state_of(app, one).1 == Role::Working);
    Kids::Folded(children.len(), working.count())
}

/// The row's two lines: the title, then the number, the state and the age.
pub fn height(tokens: &Tokens) -> f32 {
    (tokens.sm + tokens.line) * 2.0 + tokens.xs
}

pub fn draw(ctx: &mut Ctx, app: &AppState, rect: Rect, (open, kids): (&Open, Kids)) {
    rows(ctx, app, rect, (open, kids, 0.0, Role::Text));
}

/// A child as its parent stands, set in under it.
pub fn draw_child(ctx: &mut Ctx, app: &AppState, rect: Rect, open: &Open) {
    let indent = ctx.tokens.lg;
    rows(ctx, app, rect, (open, Kids::None, indent, Role::Muted));
}

/// The title across the first line, a parent's fold before it; the rest on the second.
fn rows(ctx: &mut Ctx, app: &AppState, rect: Rect, (open, kids, indent, role): Shape<'_>) {
    let id = &open.session.id;
    let row = grounded(ctx, app, rect, id);
    let (xs, sm, md) = (ctx.tokens.xs, ctx.tokens.sm, ctx.tokens.md);
    let mut body = row.pad(Edges::across(md + indent, md));
    from_top(&mut body, 0.0, sm);
    let mut head = from_top(&mut body, ctx.tokens.line, xs);
    let under = from_top(&mut body, head.h, 0.0);
    if kids != Kids::None {
        let caret = fold(ctx, &mut head, kids == Kids::Open, Role::Ghost);
        ctx.hit(caret, Target::ParentFold(id.clone()));
    }
    Label::new(&open.session.title, ctx.styles.label(role)).draw(ctx, head);
    second(ctx, app, under, (open, kids));
}

type Shape<'a> = (&'a Open, Kids, f32, Role);

/// The number, then what the agent does or asks, or what the folded children do; the age last.
fn second(ctx: &mut Ctx, app: &AppState, mut room: Rect, (open, kids): (&Open, Kids)) {
    let (id, sm) = (&open.session.id, ctx.tokens.sm);
    waited(ctx, app, &mut room, id);
    progress(ctx, &mut room, open);
    let number = kind::number(app, open).unwrap_or_else(|| "explore".to_string());
    Label::new(&number, ctx.styles.small(Role::Faint)).left(ctx, &mut room, sm);
    if let Kids::Folded(count, working) = kids {
        let kids = if count == 1 { "child" } else { "children" };
        let said = format!("{count} {kids} \u{b7} {working} working");
        Label::new(&said, ctx.styles.small(Role::Faint)).draw(ctx, room);
        return;
    }
    match asked(app, id) {
        Some((ask, waiting)) => asking(ctx, &mut room, &ask, waiting),
        None => state(ctx, app, &mut room, open),
    }
}

/// How far the plan went, as a meter and a count left of the age; nothing without steps.
fn progress(ctx: &mut Ctx, room: &mut Rect, open: &Open) {
    let (done, all) = open.plan.progress();
    if all == 0 {
        return;
    }
    let sm = ctx.tokens.sm;
    let said = format!("{done}/{all}");
    Label::new(&said, ctx.styles.small(Role::Faint)).right(ctx, room, sm);
    let wide = (ctx.tokens.xl * 2.0 + ctx.tokens.lg).min(room.w / 2.0);
    let gauge = from_right(room, wide, sm);
    let share = crate::views::session::plan::share(&open.plan);
    groove_ui_kit::widgets::meter(ctx, gauge, share, Role::Working);
}

/// The row's tint, then its held or hovered ground over it.
fn grounded(ctx: &mut Ctx, app: &AppState, rect: Rect, id: &SessionId) -> Rect {
    if let Some(role) = tint_of(app, id) {
        ground(ctx, rect, Ground::RowTint(role));
    }
    let up = app.session.selected.as_ref() == Some(id);
    flat_row(ctx, rect, Target::Session(id.clone()), up)
}

/// Attention while it asks, done while done and unseen.
fn tint_of(app: &AppState, id: &SessionId) -> Option<Role> {
    let activity = app.agent.activity(id)?;
    match (&activity.status, activity.asks.is_empty()) {
        (_, false) | (AgentStatus::Asking, _) => Some(Role::Attention),
        (AgentStatus::Done { seen: false }, _) => Some(Role::Ok),
        _ => None,
    }
}

/// The first write the session waits on, and how many wait in all.
fn asked(app: &AppState, id: &SessionId) -> Option<(Ask, usize)> {
    let asks = &app.agent.activity(id)?.asks;
    Some((asks.first()?.clone(), asks.len()))
}

/// `asks to commit`: what a write does, as the rail and the sheet say it.
pub(crate) fn asks_to(op: &str) -> String {
    format!(
        "asks to {}",
        groove_controllers::agent_service::tools::verb(op)
    )
}

/// The write in the attention colour where the state stands.
fn asking(ctx: &mut Ctx, line: &mut Rect, ask: &Ask, waiting: usize) {
    let label = match waiting {
        1 => asks_to(&ask.op),
        n => format!("{} · +{}", asks_to(&ask.op), n - 1),
    };
    Label::new(&label, ctx.styles.small(Role::Attention)).left(ctx, line, 0.0);
}

fn activity_age(ctx: &Ctx, app: &AppState, id: &SessionId) -> Option<String> {
    let activity = app.agent.activity(id)?;
    Some(ago(activity.changed_at.age_at(ctx.now)))
}

/// How long the agent has waited, at the right of `room`.
fn waited(ctx: &mut Ctx, app: &AppState, room: &mut Rect, id: &SessionId) {
    let sm = ctx.tokens.sm;
    let Some(text) = activity_age(ctx, app, id) else {
        from_right(room, 0.0, sm);
        return;
    };
    Label::new(&text, ctx.styles.small(Role::Ghost)).right(ctx, room, sm);
}

/// The state line. A working agent's mark turns; every other state stands still.
fn state(ctx: &mut Ctx, app: &AppState, room: &mut Rect, open: &Open) {
    let (label, role) = state_of(app, open);
    let style = ctx.styles.small(role);
    if role == Role::Working {
        let box_ = square(from_left(room, style.size, ctx.tokens.xs), style.size);
        groove_ui_kit::widgets::busy(ctx, box_, role);
    }
    Label::new(&label, style).left(ctx, room, 0.0);
}

/// What the agent is doing, and its colour.
pub(crate) fn state_of(app: &AppState, open: &Open) -> (String, Role) {
    let Some(activity) = app.agent.activity(&open.session.id) else {
        return ("idle".into(), Role::Ghost);
    };
    let label = match &activity.status {
        AgentStatus::Working => "working".into(),
        AgentStatus::Asking => "asks you".into(),
        AgentStatus::Done { .. } => "done".into(),
        AgentStatus::Idle => "idle".into(),
        AgentStatus::Exited { code } => format!("exited {code}"),
        AgentStatus::Error { message } => format!("error: {message}"),
    };
    let role = match activity.class() {
        AttentionClass::NeedsYou => Role::Attention,
        AttentionClass::Moving => Role::Working,
        AttentionClass::ActWhenYouLook => Role::Ok,
        AttentionClass::Quiet => Role::Ghost,
    };
    (label, role)
}
