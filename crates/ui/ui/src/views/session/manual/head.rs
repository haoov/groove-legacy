//! The status line: the key mode, the modes, what the agent does, `? keys`, `+` and `split`.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::AgentStatus;
use groove_types::chat::{Chat, Entry, Glance};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::{Label, lasted};
use groove_ui_kit::widgets::{Button, Side, Tab, Text, cap, glass_hoverable, tab_group};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::{Mode, View};
use crate::{KeyMode, Ui};

pub(super) fn draw(ctx: &mut Ctx, line: Rect, (app, ui, open): (&AppState, &Ui, &Open)) {
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = line.pad(Edges::across(sm, sm));
    actions(ctx, &mut room);
    let (word, role) = match ui.key_mode(app) {
        KeyMode::Normal => ("normal", Role::Muted),
        KeyMode::Insert => ("insert", Role::Accent),
    };
    cap(ctx, &mut room, word, role);
    tab_group(ctx, &mut room, modes(app, ui), (Side::Left, md));
    let mut room = room.pad(Edges::across(md, md));
    keys(ctx, &mut room);
    match glance(app, open) {
        Some(glance) => working(ctx, room, &glance),
        None => {
            let (word, role) = state(app, open);
            let wide = ctx.measure(&word.to_uppercase(), &ctx.styles.tag(role));
            if wide <= room.w {
                cap(ctx, &mut room, word, role);
            }
        }
    }
}

/// A tab each mode the session brings, the one up held.
fn modes(app: &AppState, ui: &Ui) -> Vec<Tab<'static, Target>> {
    let offered = View::offered(app);
    Mode::ALL
        .into_iter()
        .filter_map(|mode| {
            ui.session.brought(mode, &offered)?;
            let on = ui.session.shows_mode(mode);
            Some(Tab::new(mode.label(), Target::ModeTab(mode), on).text(Text::Body))
        })
        .collect()
}

/// What splits the selected tab and what opens a new one, at the right of `room`.
fn actions(ctx: &mut Ctx, room: &mut Rect) {
    let (ground, hover) = (ctx.styles.ground(), ctx.styles.glass_hover());
    let splits = Button::new("split", Target::ShellSplit, Role::Muted, ground);
    splits.flat().hover(hover).right(ctx, room, ctx.tokens.xs);
    let new = Button::icon(Mark::Add, 0, Target::ShellNew, Role::Muted);
    new.right(ctx, room, ctx.tokens.sm);
}

/// `? keys` at the right of what the modes leave, while it fits whole.
fn keys(ctx: &mut Ctx, room: &mut Rect) {
    let (ground, hover) = (ctx.styles.ground(), ctx.styles.glass_hover());
    let keys = Button::new("? keys", Target::KeysPopup, Role::Faint, ground);
    let keys = keys.flat().hover(hover);
    if keys.width(ctx) <= room.w {
        keys.right(ctx, room, ctx.tokens.md);
    }
}

/// What the agent runs now, while it works and was not just interrupted.
fn glance(app: &AppState, open: &Open) -> Option<Glance> {
    if !works(app, open) {
        return None;
    }
    let chat = app.agent.chat(&open.session.id);
    Some(match chat.and_then(|one| one.entries().last()) {
        Some(Entry::Glance(glance)) => glance.clone(),
        _ => Glance {
            since: chat.and_then(Chat::now),
            ..Glance::default()
        },
    })
}

/// Whether the session's agent works now, and was not just interrupted.
fn works(app: &AppState, open: &Open) -> bool {
    let agent = app.agent.agent(&open.session.id);
    let last = app
        .agent
        .chat(&open.session.id)
        .and_then(|one| one.entries().last());
    let stopped = matches!(last, Some(Entry::Interrupted));
    !stopped && agent.is_some_and(|one| one.activity.status == AgentStatus::Working)
}

/// `RUNNING`, what the agent does, and how long; a click brings `AGENT` up.
fn working(ctx: &mut Ctx, line: Rect, glance: &Glance) {
    glass_hoverable(ctx, line, Target::ViewTab(View::Agent));
    let mut room = line;
    let since = glance.steps.last().and_then(|one| one.at).or(glance.since);
    if let Some(since) = since {
        let took = lasted(since.age_at(ctx.now));
        Label::new(&took, ctx.styles.log(Role::Accent)).right(ctx, &mut room, ctx.tokens.sm);
    }
    let word = if glance.running { "running" } else { "working" };
    cap(ctx, &mut room, word, Role::Accent);
    let doing = glance.doing.as_deref().unwrap_or_default();
    Label::new(doing, ctx.styles.code(Role::Muted)).draw(ctx, room);
}

/// The agent's state in a word while it does not work.
fn state(app: &AppState, open: &Open) -> (&'static str, Role) {
    let status = app
        .agent
        .agent(&open.session.id)
        .map(|one| &one.activity.status);
    match status {
        Some(AgentStatus::Asking) => ("asks", Role::Attention),
        Some(AgentStatus::Error { .. }) => ("failed", Role::Bad),
        Some(AgentStatus::Exited { .. }) => ("exited", Role::Faint),
        None => ("no agent", Role::Ghost),
        Some(_) => ("idle", Role::Faint),
    }
}
