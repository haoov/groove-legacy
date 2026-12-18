//! The agent's sidebar on the grid: its model, what it uses, the agents it sent, the plan.

use groove_controllers::AppState;
use groove_types::chat::Chat;
use groove_types::{Plan, SessionId, StepState};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use super::{model, subagent};
use crate::hit::Target;
use crate::menu::Gauge;
use crate::views::grid::{Itemed, Row, Since, Span, key_of};
use crate::views::session::aside::rows::{cap, fact, said};
use crate::views::session::plan;

/// The blocks: the model and its usage, the agents sent, the plan.
const MODEL: u64 = 0x4d4f_4445;
const AGENTS: u64 = 0x4147_4e54;
const PLAN: u64 = 0x504c_414e;

/// The stamps of what the rows read.
pub(crate) fn stamp(app: &AppState) -> u64 {
    let session = app.session.selected.as_ref();
    let chat = session.and_then(|one| app.agent.chat(one));
    let read = (app.agent.stamp(), chat.map_or(0, Chat::revision));
    key_of((read, model::named(app), app.session.selected_stamp()))
}

pub(crate) fn blocks(app: &AppState, cols: usize) -> Vec<(u64, Itemed<'_>)> {
    let Some(session) = app.session.selected.as_ref() else {
        return Vec::new();
    };
    let mut out = agent(app, session, cols);
    if let Some(open) = app.session.get(session) {
        out.extend(planned(&open.plan, cols));
    }
    out
}

/// The model, each gauge, then the agents sent since the user last spoke.
fn agent<'a>(app: &'a AppState, session: &SessionId, cols: usize) -> Vec<(u64, Itemed<'a>)> {
    let Some(agent) = app.agent.agent(session) else {
        return Vec::new();
    };
    let read = model::Read::of(app, session);
    let named = model::named(app).unwrap_or_else(|| "—".into());
    let mut model = fact("model", named, Role::Text);
    model.target = Some(Target::ModelButton);
    let mut items = vec![(key_of("model"), vec![model])];
    let gauges = model::gauges(read, agent);
    if !gauges.is_empty() {
        items.push((key_of("usage"), vec![Row::blank(), cap("usage", 0)]));
    }
    items.extend(
        gauges
            .iter()
            .map(|one| (key_of(one.label), gauged(one, cols))),
    );
    let mut out = vec![(MODEL, items)];
    let sent = subagent::docked(read.chat);
    if !sent.is_empty() {
        let mut items = vec![(key_of("agents"), vec![Row::blank(), cap("agents", 0)])];
        items.extend(sent.into_iter().map(|one| {
            let (word, role) = subagent::state(one.state);
            let mut row = said(format!("{} · {}", one.kind, one.task), Role::Text);
            row.end = vec![Span::thin(word, role)];
            row.target = Some(Target::Subagent(one.id.clone()));
            (key_of(&one.id), vec![row])
        }));
        out.push((AGENTS, items));
    }
    out
}

/// Its label and value, when it resets beside the value, the bar under.
fn gauged<'a>(one: &Gauge, cols: usize) -> Vec<Row<'a>> {
    let mut row = said(one.label, Role::Text);
    row.end = vec![Span::thin(one.value.clone(), Role::Muted)];
    if let Some(at) = one.resets {
        row.end.push(Span::thin(" · ", Role::Muted));
        row.end.push(Span::since(Since::Resets(at), Role::Muted));
    }
    let bar = Bar {
        fill: Some(one.used),
        tick: None,
        role: model::gauge_role(one.used),
    };
    vec![row, Row::of(vec![Span::bar(cols, bar)])]
}

/// `PLAN · 4 of 9`, its bar, the step at work and the open ones, the done ones counted.
fn planned<'a>(plan: &'a Plan, cols: usize) -> Option<(u64, Itemed<'a>)> {
    let progress = plan::progress(plan)?;
    let bar = Bar {
        fill: Some(plan::share(plan)),
        tick: None,
        role: Role::Working,
    };
    let head = vec![
        Row::blank(),
        cap(&format!("plan · {progress}"), 0),
        Row::of(vec![Span::bar(cols, bar)]),
    ];
    let mut items = vec![(key_of("plan"), head)];
    let (open, done): (Vec<_>, Vec<_>) = plan::ahead(plan)
        .into_iter()
        .partition(|one| one.state != StepState::Done);
    for one in open {
        items.push((key_of(("step", one.id)), vec![plan::step(one, None, 0)]));
    }
    if !done.is_empty() {
        let row = said(format!("{} done", done.len()), Role::Ghost);
        items.push((key_of("done"), vec![row]));
    }
    Some((PLAN, items))
}
