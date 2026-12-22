//! The session's plan as the agent reads it and changes it, with no human deciding first.

use groove_agent_service::Call;
use groove_types::{Author, Op, Plan, StepState, Summary, Timestamp};

use crate::{AppState, Services, Spawner};

pub(super) fn get(state: &AppState, call: Call) {
    match state.session.get(&super::session(&call)) {
        Some(open) => call.reply.said(listed(&open.plan)),
        None => call.reply.failed(super::NO_SESSION),
    }
}

/// The ops applied as the agent's, or as RESUME's with a summary; the plan kept, then answered.
pub(super) fn update(state: &mut AppState, services: &Services, spawner: &dyn Spawner, call: Call) {
    let session = super::session(&call);
    let ops = match ops(&call.arguments["ops"]) {
        Ok(ops) => ops,
        Err(why) => return call.reply.failed(why),
    };
    let summary = call
        .text("summary")
        .map(str::trim)
        .filter(|one| !one.is_empty());
    let turns = state.agent.chat(&session).map(|chat| chat.turns());
    let Some(open) = state.session.get_mut(&session) else {
        return call.reply.failed(super::NO_SESSION);
    };
    let (now, by) = (
        Timestamp::now(),
        match summary {
            Some(_) => Author::Resume,
            None => Author::Agent,
        },
    );
    if let Err(why) = open.plan.apply(&ops, by, now) {
        return call.reply.failed(why);
    }
    if let Some(text) = summary {
        open.summed(Summary {
            text: text.to_string(),
            written_at: now,
            turns: turns.and_then(|one| u32::try_from(one).ok()),
        });
    }
    let answer = listed(&open.plan);
    crate::plan::kept(
        state,
        services,
        spawner,
        &session,
        move |written| match written {
            Ok(()) => call.reply.said(answer),
            Err(why) => call.reply.failed(why),
        },
    );
}

fn ops(given: &serde_json::Value) -> Result<Vec<Op>, String> {
    let Some(all) = given.as_array() else {
        return Err("update_plan needs ops, a list".to_string());
    };
    all.iter().map(op).collect()
}

fn op(one: &serde_json::Value) -> Result<Op, String> {
    let id = || {
        let id = one["id"].as_u64().and_then(|id| u32::try_from(id).ok());
        id.ok_or_else(|| format!("{one} needs an id"))
    };
    let text = || {
        let text = one["text"].as_str().map(str::to_string);
        text.ok_or_else(|| format!("{one} needs a text"))
    };
    let before = one["before"].as_u64().and_then(|id| u32::try_from(id).ok());
    Ok(match one["op"].as_str().unwrap_or_default() {
        "add" => Op::Add {
            text: text()?,
            before,
        },
        "tick" => Op::Tick(id()?),
        "untick" => Op::Untick(id()?),
        "start" => Op::Start(id()?),
        "edit" => Op::Edit {
            id: id()?,
            text: text()?,
        },
        "move" => Op::Move { id: id()?, before },
        "remove" => Op::Remove(id()?),
        other => return Err(format!("no op {other:?}")),
    })
}

/// The plan as the agent reads it: the summary, then a step a line.
fn listed(plan: &Plan) -> String {
    let mut out = match &plan.summary {
        Some(summary) => format!("summary: {}\n", summary.text),
        None => "summary: none yet\n".to_string(),
    };
    if plan.steps.is_empty() {
        out.push_str("no steps yet");
    }
    for step in &plan.steps {
        let mark = match step.state {
            StepState::Open => "[ ]",
            StepState::Now => "[>]",
            StepState::Done => "[x]",
        };
        let by = step.by.label();
        out.push_str(&format!("{} {mark} {} ({by})\n", step.id, step.text));
    }
    out
}
