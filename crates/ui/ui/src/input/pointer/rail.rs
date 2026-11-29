//! A click on the rail's own parts: a session opened on its ask, a window folded, the feed narrowed.
//! A press on a session's row takes hold of it, to carry it elsewhere on the rail.

use groove_controllers::{AppState, Command, agent, session};
use groove_types::SessionId;

use crate::hit::Target;
use crate::layout::Layout;
use crate::views::rail::{landing, rows_of, slot_at, top_of};
use crate::{Held, Ui};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::CLICK_SLOP;

/// A press on a row of the rail's list holds its session; a child follows its parent instead.
pub(super) fn takes(
    ui: &mut Ui,
    app: &AppState,
    id: &SessionId,
    (x, y): (f32, f32),
    metrics: Metrics,
) {
    let tokens = metrics.tokens();
    let rows = rows_of(&tokens, Layout::of(metrics, ui).sessions);
    if !rows.contains(x, y) {
        return;
    }
    let Some(top) = top_of(&tokens, app, ui, rows, id) else {
        return;
    };
    ui.rail.drop = None;
    ui.held = Some(Held::Session {
        id: id.clone(),
        from: y,
        grip: y - top,
        at: y,
    });
}

/// The carried row follows the pointer once it has left the press, over the gap nearest it.
pub(super) fn carried(y: f32, ui: &mut Ui, app: &AppState, metrics: Metrics) {
    let Some(Held::Session { from, at, .. }) = &mut ui.held else {
        return;
    };
    *at = y;
    if ui.rail.drop.is_none() && (y - *from).abs() <= CLICK_SLOP * metrics.scale {
        return;
    }
    let tokens = metrics.tokens();
    let rows = rows_of(&tokens, Layout::of(metrics, ui).sessions);
    ui.rail.drop = slot_at(&tokens, app, ui, rows, y);
}

/// The carry let go: the session placed where it landed.
pub(super) fn dropped(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let landed = landing(app, ui);
    ui.rail.drop = None;
    let Some((session, section, index)) = landed else {
        return Vec::new();
    };
    let place = session::Command::Place {
        session,
        section,
        index,
    };
    vec![Command::Session(place)]
}

/// The rail's own targets; anything else is not its to answer.
pub(super) fn acted(target: &Target, ui: &mut Ui, app: &AppState) -> Option<Vec<Command>> {
    if folded(target, ui) {
        return Some(Vec::new());
    }
    match target {
        Target::FeedCopy(text) => {
            let copy = groove_controllers::cluster::Command::CopyValue { text: text.clone() };
            Some(vec![Command::Cluster(copy)])
        }
        Target::SectionFold(section) => {
            ui.rail.shut.toggle(*section);
            Some(Vec::new())
        }
        Target::FeedRun(key) => {
            ui.rail.open = (ui.rail.open != Some(*key)).then_some(*key);
            Some(Vec::new())
        }
        Target::RoutineRun(id) => {
            let run = agent::Command::RunRoutine { id: id.clone() };
            Some(vec![Command::Agent(run)])
        }
        Target::Session(session) => {
            let opened = super::opened_session(session.clone());
            let ask = app.agent.activity(session).and_then(|one| one.asks.first());
            if let Some(ask) = ask {
                ui.examine(ask.id.clone());
            }
            Some(opened)
        }
        Target::FeedLine(Some(session), _) => Some(super::opened_session(session.clone())),
        Target::FeedLine(None, _) => Some(Vec::new()),
        Target::Approve(id) => Some(answered(ui, agent::Command::Approve { id: id.clone() })),
        Target::Refuse(id) => Some(answered(ui, agent::Command::Refuse { id: id.clone() })),
        Target::Sheet => Some(Vec::new()),
        _ => None,
    }
}

/// The panel folded or its tab switched, or a parent folded over its children.
fn folded(target: &Target, ui: &mut Ui) -> bool {
    match target {
        Target::RailFold => ui.rail.stowed = !ui.rail.stowed,
        Target::RailTab(feeding) => {
            ui.rail.stowed = !ui.rail.stowed && ui.rail.feeding == *feeding;
            ui.rail.feeding = *feeding;
        }
        Target::ParentFold(id) => {
            let parents = &mut ui.rail.parents;
            match parents.iter().position(|one| one == id) {
                Some(at) => drop(parents.remove(at)),
                None => parents.push(id.clone()),
            }
        }
        _ => return false,
    }
    true
}

/// A write decided, and the sheet that showed it put away.
fn answered(ui: &mut Ui, answer: agent::Command) -> Vec<Command> {
    ui.close(|one| matches!(one, crate::Overlay::Examining(_)));
    vec![Command::Agent(answer)]
}
