use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::{AgentStatus, Ask, AttentionClass, SessionId};

use super::kind;
use crate::components::asks_to;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::{ground, square};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::flat_row;

/// The row's two lines: the title, then the number, the state and the age.
pub fn height(tokens: &Tokens) -> f32 {
    (tokens.sm + tokens.line) * 2.0 + tokens.xs
}

/// The title across the first line; the rest on the second.
pub fn draw(ctx: &mut Ctx, app: &AppState, rect: Rect, open: &Open) {
    let id = &open.session.id;
    let row = grounded(ctx, app, rect, id);
    let (xs, sm, md) = (ctx.tokens.xs, ctx.tokens.sm, ctx.tokens.md);
    let body = row.pad(Edges::across(md, md));
    let line = ctx.tokens.line;
    let specs = [
        Spec::tall(sm),
        Spec::tall(line),
        Spec::tall(xs),
        Spec::tall(line),
        Spec::fill(),
    ];
    let [_, head, _, under, _] = column_in(body, specs);
    Label::new(&open.session.title, ctx.styles.label(Role::Text)).draw(ctx, head);
    second(ctx, app, under, open);
}

/// The number, then what the agent does or asks; the age last.
fn second(ctx: &mut Ctx, app: &AppState, mut room: Rect, open: &Open) {
    let (id, sm) = (&open.session.id, ctx.tokens.sm);
    waited(ctx, app, &mut room, id);
    progress(ctx, &mut room, open);
    let number = kind::number(app, open).unwrap_or_else(|| "explore".to_string());
    let faint = ctx.styles.small(Role::Faint);
    let Some((ask, waiting)) = asked(app, id) else {
        Label::new(&number, faint).left(ctx, &mut room, sm);
        return state(ctx, app, &mut room, open);
    };
    let label = ask_label(&ask, waiting);
    let style = ctx.styles.small(Role::Attention);
    let both = ctx.measure(&number, &faint) + sm + ctx.measure(&label, &style);
    if both <= room.w {
        Label::new(&number, faint).left(ctx, &mut room, sm);
    }
    Label::new(&label, style).left(ctx, &mut room, 0.0);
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
    let gauge;
    [*room, _, gauge] = row_in(*room, [Spec::fill(), Spec::wide(sm), Spec::wide(wide)]);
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
    if !app.agent.asks(id).is_empty() {
        return Some(Role::Attention);
    }
    match &app.agent.activity(id)?.status {
        AgentStatus::Asking => Some(Role::Attention),
        AgentStatus::Done { seen: false } => Some(Role::Ok),
        _ => None,
    }
}

/// The first write the session waits on, and how many wait in all.
fn asked(app: &AppState, id: &SessionId) -> Option<(Ask, usize)> {
    let asks = app.agent.asks(id);
    Some((asks.first()?.clone(), asks.len()))
}

/// What the row asks, and how many more wait.
fn ask_label(ask: &Ask, waiting: usize) -> String {
    match waiting {
        1 => asks_to(&ask.op),
        n => format!("{} · +{}", asks_to(&ask.op), n - 1),
    }
}

fn activity_age(ctx: &Ctx, app: &AppState, id: &SessionId) -> Option<String> {
    let activity = app.agent.activity(id)?;
    Some(ago(activity.changed_at.age_at(ctx.now)))
}

/// How long the agent has waited, at the right of `room`.
fn waited(ctx: &mut Ctx, app: &AppState, room: &mut Rect, id: &SessionId) {
    let sm = ctx.tokens.sm;
    let Some(text) = activity_age(ctx, app, id) else {
        [*room, _] = row_in(*room, [Spec::fill(), Spec::wide(sm)]);
        return;
    };
    Label::new(&text, ctx.styles.small(Role::Ghost)).right(ctx, room, sm);
}

/// The state line. A working agent's mark turns; every other state stands still.
fn state(ctx: &mut Ctx, app: &AppState, room: &mut Rect, open: &Open) {
    let (label, role) = state_of(app, open);
    let style = ctx.styles.small(role);
    if role == Role::Working {
        let (size, xs) = (style.size, ctx.tokens.xs);
        let mark;
        [mark, _, *room] = row_in(*room, [Spec::wide(size), Spec::wide(xs), Spec::fill()]);
        let box_ = square(mark, size);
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
    let role = match app.agent.class(&open.session.id) {
        AttentionClass::NeedsYou => Role::Attention,
        AttentionClass::Moving => Role::Working,
        AttentionClass::ActWhenYouLook => Role::Ok,
        AttentionClass::Quiet => Role::Ghost,
    };
    (label, role)
}
