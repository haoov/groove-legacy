//! The agent pane: its transcript over Groove's own prompt.

pub(crate) mod aside;
pub(crate) mod asked;
pub(crate) mod attached;
pub(crate) mod chat;
pub(crate) mod edits;
mod entry;
pub(crate) mod grid;
pub(crate) mod model;
pub(crate) mod offered;
pub(crate) mod parts;
pub(crate) mod proposed;
pub(crate) mod rows;
mod state;
pub(crate) mod steps;
mod subagent;

use groove_controllers::AppState;
use groove_controllers::agent_service::Agent;
use groove_controllers::session_service::Open;
use groove_types::{AgentStatus, Worktree};

pub use state::{AgentUi, Band};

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
        _ => conversation(ctx, (app, ui), agent),
    }
}

/// The conversation, and over it what the agent asks; a sleeping agent's as it stood.
fn conversation(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), agent: Option<&Agent>) {
    let foot = foot(ctx);
    let first = agent.and_then(|one| one.permissions.first());
    let asked = first.map(|one| (one, ui.agent.picked(&one.id).len()));
    let ends = asked::ends(ctx, asked, foot);
    chat::draw(ctx, app, ui, ends);
    ctx.layer();
    if asked.is_some() {
        asked::draw(ctx, app, ui, foot);
    }
}

/// The pane's foot, centred and no wider than the palette.
fn foot(ctx: &Ctx) -> Rect {
    let (sm, xs) = (ctx.tokens.sm, ctx.tokens.xs);
    let room = ctx.app.layout.agent.pad(Edges::across(sm + xs, sm + xs));
    let wide = room.w.min(ctx.tokens.palette);
    let room = room.align((wide, room.h), Align::Center, Align::Start);
    groove_ui_kit::shape::band(room, room.h - xs, 0.0)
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
