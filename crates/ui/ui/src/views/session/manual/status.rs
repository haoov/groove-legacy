//! The drawer's status line: the key mode, its input, what the agent does, `? keys`, `+`, `split`.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::AgentStatus;
use groove_types::chat::{Chat, Entry, Glance};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::{Label, lasted};
use groove_ui_kit::widgets::{Button, Tab, cap, glass_hoverable, status_line, status_tabs};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::View;
use crate::views::session::agent_pane::Band;
use crate::{Focus, Ui};

/// The line at the foot of `room`; `room` keeps what stands above.
pub(super) fn draw(ctx: &mut Ctx, room: &mut Rect, (app, ui, open): (&AppState, &Ui, &Open)) {
    let on = ui.focus == Focus::Drawer;
    let line = status_line(ctx, room);
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut line = line.pad(Edges::across(sm, md));
    if on {
        crate::views::session::status::chip(ctx, &mut line, app, ui);
    }
    status_tabs(ctx, &mut line, inputs(ui), true);
    actions(ctx, &mut line, terminals(app, open));
    let mut line = line.pad(Edges::across(md, 0.0));
    match glance(app, open) {
        Some(glance) => working(ctx, line, &glance),
        None => {
            let (word, role) = state(app, open);
            let wide = ctx.measure(&word.to_uppercase(), &ctx.styles.tag(role));
            if wide <= line.w {
                cap(ctx, &mut line, word, role);
            }
        }
    }
}

/// A tab each input the drawer takes: its terminal, the agent's line, `:` and `?`.
fn inputs(ui: &Ui) -> Vec<Tab<'static, Target>> {
    let shown = ui.input();
    let each = [
        ("terminal", None),
        ("agent", Some(Band::Agent)),
        (":", Some(Band::Command)),
        ("?", Some(Band::Find)),
    ];
    each.into_iter()
        .map(|(label, band)| Tab::new(label, Target::DrawerInput(band), band == shown))
        .collect()
}

/// How many terminals the session holds, past one.
fn terminals(app: &AppState, open: &Open) -> Option<String> {
    let shells = app.shell.shells(&open.session.id)?;
    let count: usize = shells.tabs.iter().map(|tab| tab.panes.len()).sum();
    (count > 1).then(|| format!("{count} terminals"))
}

/// `? keys`, `+`, `split` and the terminals' count at the right of `room`, each while it fits.
fn actions(ctx: &mut Ctx, room: &mut Rect, count: Option<String>) {
    let (ground, hover) = (ctx.styles.ground(), ctx.styles.glass_hover());
    let keys = Button::new("? keys", Target::KeysPopup, Role::Faint, ground);
    let keys = keys.flat().hover(hover);
    if keys.width(ctx) <= room.w {
        keys.right(ctx, room, ctx.tokens.md);
    }
    let splits = Button::new("split", Target::ShellSplit, Role::Faint, ground);
    splits.flat().hover(hover).right(ctx, room, ctx.tokens.xs);
    let new = Button::icon(Mark::Add, 0, Target::ShellNew, Role::Faint);
    new.right(ctx, room, ctx.tokens.sm);
    if let Some(count) = count {
        Label::new(&count, ctx.styles.log(Role::Faint)).right(ctx, room, ctx.tokens.md);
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
