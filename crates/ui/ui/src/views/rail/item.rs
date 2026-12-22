//! A session's rows on the rail: its title, then its number, what its agent does, its plan and age.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{AgentStatus, Ask, AttentionClass, SessionId};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use super::kind;
use crate::components::asks_to;
use crate::grid::{Folding, Ground, Row, Since, Span};
use crate::hit::Target;

/// The rows a session takes: its title, its state, a blank under them.
pub(crate) const ROWS: usize = 3;

/// The cells the plan's meter takes.
const METER: usize = 6;

/// The session's rows, each folding back to its section and tinted while it waits on the user.
pub(crate) fn rows<'a>(app: &'a AppState, open: &'a Open, cols: usize) -> Vec<Row<'a>> {
    let id = &open.session.id;
    let under = Row {
        ground: tint_of(app, id).map_or(Ground::Plain, Ground::Tint),
        fold: Some(Folding {
            target: Target::SectionFold(open.state.section),
            head: false,
            open: true,
        }),
        ..Row::default()
    };
    let title = Row {
        spans: vec![
            Span::gap(1),
            Span::named(open.session.title.as_str(), shown_role(app, id)),
        ],
        target: Some(Target::Session(id.clone())),
        ..under.clone()
    };
    let end = ended(app, open);
    let room = cols.saturating_sub(end.iter().map(Span::width).sum::<usize>() + 1);
    let second = Row {
        spans: second(app, open, room),
        end,
        joined: true,
        ..under.clone()
    };
    let blank = Row {
        joined: true,
        ..under
    };
    vec![title, second, blank]
}

/// The session shown in the middle stands in the accent.
fn shown_role(app: &AppState, id: &SessionId) -> Role {
    match app.session.selected.as_ref() == Some(id) {
        true => Role::Accent,
        false => Role::Text,
    }
}

/// The number, then what the agent asks or does; an ask too long for `room` takes the number's place.
fn second<'a>(app: &AppState, open: &Open, room: usize) -> Vec<Span<'a>> {
    let id = &open.session.id;
    let number = kind::number(app, open).unwrap_or_else(|| "explore".to_string());
    let mut out = vec![Span::gap(1)];
    let numbered = [Span::thin(number, Role::Faint), Span::gap(1)];
    if let Some((ask, waiting)) = asked(app, id) {
        let ask = Span::thin(ask_label(&ask, waiting), Role::Attention);
        let wide: usize = numbered.iter().map(Span::width).sum();
        if 1 + wide + ask.width() <= room {
            out.extend(numbered);
        }
        out.push(ask);
        return out;
    }
    out.extend(numbered);
    let (label, role) = state_of(app, open);
    if role == Role::Working {
        out.extend([Span::icon(Mark::Busy, role), Span::gap(1)]);
    }
    out.push(Span::thin(label, role));
    out
}

/// How far the plan went, as a meter and a count, then how long the agent has waited.
fn ended<'a>(app: &AppState, open: &Open) -> Vec<Span<'a>> {
    let mut out = Vec::new();
    let (done, all) = open.plan.progress();
    if all > 0 {
        let share = crate::views::session::plan::share(&open.plan);
        let bar = Bar {
            fill: Some(share),
            tick: None,
            role: Role::Working,
        };
        let said = format!("{done}/{all}");
        out.extend([
            Span::bar(METER, bar),
            Span::gap(1),
            Span::thin(said, Role::Faint),
        ]);
        out.push(Span::gap(1));
    }
    if let Some(activity) = app.agent.activity(&open.session.id) {
        out.push(Span::since(Since::Ago(activity.changed_at), Role::Ghost));
    }
    out.push(Span::gap(1));
    out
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

/// What the agent is doing, and its colour.
fn state_of(app: &AppState, open: &Open) -> (String, Role) {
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
