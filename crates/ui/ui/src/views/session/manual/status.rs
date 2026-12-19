//! The drawer's status line: the key mode, its input, what the agent does, `? keys`.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::AgentStatus;
use groove_types::chat::{Chat, Entry, Glance};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::grid::{status, tab};

use crate::ctx::Ctx;
use crate::grid::{Face, Row, Since, Span};
use crate::hit::Target;
use crate::views::session::View;
use crate::views::session::agent_pane::Band;
use crate::views::session::status::badged;
use crate::{Focus, Ui};

/// The line at the foot of `room`; `room` keeps what stands above.
pub(super) fn draw(ctx: &mut Ctx, room: &mut Rect, (app, ui, open): (&AppState, &Ui, &Open)) {
    let mut row = Row::blank();
    if ui.focus == Focus::Drawer {
        badged(&mut row, app, ui);
    }
    row.spans.extend(inputs(ui));
    row.spans.push(Span::gap(2));
    match glance(app, open) {
        Some(glance) => working(&mut row, &glance),
        None => {
            let (word, role) = state(app, open);
            row.spans.push(Span::named(word.to_uppercase(), role));
        }
    }
    row.end.push(
        Span::named("? keys", Role::Faint)
            .on(Target::KeysPopup)
            .lit(),
    );
    status(ctx, room, row);
}

/// A tab each input the drawer takes: its terminal, the agent's line, `:` and `?`.
fn inputs(ui: &Ui) -> Vec<Span<'static>> {
    let shown = ui.input();
    let each = [
        ("TERMINAL", None),
        ("AGENT", Some(Band::Agent)),
        (":", Some(Band::Command)),
        ("?", Some(Band::Find)),
    ];
    each.into_iter()
        .flat_map(|(label, band)| tab(label, (band == shown, Target::DrawerInput(band))))
        .collect()
}

/// `RUNNING`, what the agent does, and how long; a click brings `AGENT` up.
fn working(row: &mut Row<'static>, glance: &Glance) {
    row.target = Some(Target::ViewTab(View::Agent));
    let word = if glance.running { "RUNNING" } else { "WORKING" };
    let doing = glance.doing.clone().unwrap_or_default();
    row.spans.extend([
        Span::named(word, Role::Accent),
        Span::gap(1),
        Span::thin(doing, Role::Muted).face(Face::Code),
    ]);
    let since = glance.steps.last().and_then(|one| one.at).or(glance.since);
    if let Some(since) = since {
        row.end.extend([
            Span::since(Since::Lasted(since), Role::Accent),
            Span::gap(2),
        ]);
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
