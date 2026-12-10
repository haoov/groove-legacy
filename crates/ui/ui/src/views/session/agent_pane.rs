//! The agent pane: its transcript over Groove's own prompt.

pub(crate) mod aside;
mod asked;
mod chat;
mod edits;
pub(crate) mod entry;
pub(crate) mod model;
pub(crate) mod offered;
mod parts;
pub(crate) mod ran;
mod state;
pub(crate) mod steps;
mod subagent;

use groove_controllers::AppState;
use groove_controllers::agent_service::Agent;
use groove_controllers::session_service::Open;
use groove_types::{AgentStatus, Worktree};

pub use state::AgentUi;

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_gfx::{Align, Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row;

/// The agent's conversation, or why its agent did not start.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    let Some(open) = app.session.selected() else {
        return;
    };
    let pane = ctx.app.layout.agent;
    ctx.hit(pane, Target::Agent);

    let agent = app.agent.agent(&open.session.id);
    match agent
        .filter(|one| one.stream.is_none())
        .map(|one| &one.activity.status)
    {
        Some(AgentStatus::Error { message }) => note(ctx, message),
        _ => conversation(ctx, (app, ui), (open, agent)),
    }
}

/// The conversation, and over it what the agent asks; a sleeping agent's as it stood.
fn conversation(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    (open, agent): (&Open, Option<&Agent>),
) {
    let chat = app.agent.chat(&open.session.id);
    let working = agent.is_some_and(|one| one.activity.status == AgentStatus::Working);
    let foot = foot(ctx, super::working::works(app, open));
    let first = agent.and_then(|one| one.permissions.first());
    let asked = first.map(|one| (one, ui.agent.picked(&one.id).len()));
    let place = placed(open);
    let ends = asked::ends(ctx, asked, foot);
    let sent = subagent::docked(chat);
    let wanted: Vec<&str> = sent.iter().map(|one| one.id.as_str()).collect();
    let bound = app.shell.bound(&open.session.id);
    let terminal = bound.and_then(|one| one.shell.terminal.as_ref());
    let ran = terminal.map(|one| one.runs()).unwrap_or_default();
    let live = terminal
        .and_then(|one| one.live())
        .map(|(screen, from)| ran::Live {
            screen,
            from,
            focused: ui.agent.run_keys && ui.focus == crate::Focus::Agent,
        });
    let seen = (ui, &ran[..], live.as_ref());
    chat::draw(ctx, (open, chat, working), seen, (ends, &wanted));
    ctx.layer();
    if let Some((one, picked)) = asked {
        let scrolled = ui.agent.asked_scroll(&one.id);
        asked::draw(ctx, (one, picked, scrolled), (foot, &place));
    }
}

/// The pane's foot, centred and no wider than the palette; over the agent's bar while it works.
fn foot(ctx: &Ctx, working: bool) -> Rect {
    let (sm, xs) = (ctx.tokens.sm, ctx.tokens.xs);
    let bar = if working {
        super::working::tall(ctx)
    } else {
        0.0
    };
    let room = ctx.app.layout.agent.pad(Edges::across(sm + xs, sm + xs));
    let wide = room.w.min(ctx.tokens.palette);
    let room = room.align((wide, room.h), Align::Center, Align::Start);
    groove_ui_kit::shape::band(room, room.h - xs - bar, 0.0)
}

/// `groove · feat/x`: the session's first worktree, where an ask acts.
fn placed(open: &Open) -> String {
    let first = open.worktrees.first();
    first.map_or_else(String::new, |one| format!("{} · {}", one.repo, one.branch))
}

fn note(ctx: &mut Ctx, text: &str) {
    let style = ctx.styles.body(Role::Faint);
    let (pad, pane) = (ctx.tokens.md, ctx.app.layout.agent);
    let rect = groove_ui_kit::shape::band(pane, ctx.tokens.sm, ctx.tokens.row);
    row(ctx, rect, pad, text, style);
}

/// The session's worktree that holds `path`, and the path inside it.
pub(crate) fn within<'a>(open: &'a Open, path: &str) -> Option<(&'a Worktree, String)> {
    open.worktrees
        .iter()
        .filter_map(|one| {
            let rest = path.strip_prefix(one.path.trim_end_matches('/'))?;
            Some((one, rest.strip_prefix('/')?.to_string()))
        })
        .max_by_key(|(one, _)| one.path.len())
}
