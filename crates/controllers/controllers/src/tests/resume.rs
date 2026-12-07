//! The session's resume asked of its agent, and the plan it changes through `update_plan`.

use groove_types::SessionId;
use serde_json::json;

use crate::tests::fixture::{self, until};
use crate::tests::tools::asked;
use crate::{AppState, Command, Services, SyncSpawner, agent, dispatch, session};

/// The explorer, in the store as well, its agent started on its stream.
fn started(state: &mut AppState, services: &Services, spawner: &SyncSpawner) -> SessionId {
    let open = state.session.open[0].session.clone();
    let store = services.session.store();
    spawner
        .block_on(store.create_explorer(&open))
        .expect("the explorer stored");
    let id = open.id;
    let start = agent::Command::Start {
        session: id.clone(),
    };
    dispatch(Command::Agent(start), state, services, spawner);
    until(spawner, services, state, |s| s.agent.stream(&id).is_some());
    id
}

fn resuming(state: &AppState, id: &SessionId) -> bool {
    state.session.get(id).expect("open").resuming
}

#[test]
fn resume_sends_the_skill_to_the_agent_and_waits_until_an_interrupt() {
    let (home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    assert!(resuming(&state, &id), "writing until the resume lands");
    let heard = || fixture::heard(home.path(), "explorer-1").map(|(_, said)| said);
    until(&spawner, &services, &mut state, |_| {
        heard() == Some(vec![session::RESUME.to_string()])
    });
    let stop = agent::Command::Interrupt {
        session: id.clone(),
    };
    dispatch(Command::Agent(stop), &mut state, &services, &spawner);
    assert!(!resuming(&state, &id), "an interrupt ends the wait");
}

#[test]
fn resume_wakes_a_sleeping_agent_and_waits_on_it() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = SessionId::new("explorer-1");
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    assert!(resuming(&state, &id));
    until(&spawner, &services, &mut state, |s| {
        s.agent.stream(&id).is_some()
    });
}

fn planned(
    (state, services, spawner): (&mut AppState, &Services, &SyncSpawner),
    id: &SessionId,
    arguments: serde_json::Value,
) -> groove_agent_service::Answer {
    asked(
        state,
        services,
        spawner,
        id.as_str(),
        "update_plan",
        arguments,
    )
}

#[test]
fn update_plan_adds_a_step_before_another_and_keeps_the_plan_in_the_store() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let ops = json!({ "ops": [
        { "op": "add", "text": "port the tab" },
        { "op": "add", "text": "push" },
        { "op": "add", "text": "test it", "before": 2 },
        { "op": "start", "id": 1 },
    ]});
    let answer = planned((&mut state, &services, &spawner), &id, ops);
    assert!(!answer.failed, "{}", answer.text);
    assert!(
        answer.text.contains("3 [ ] test it (the agent)"),
        "{}",
        answer.text
    );
    let plan = &state.session.get(&id).expect("open").plan;
    let texts: Vec<&str> = plan.steps.iter().map(|one| one.text.as_str()).collect();
    assert_eq!(texts, ["port the tab", "test it", "push"]);
    let stored = spawner
        .block_on(services.session.store().plan_of(&id))
        .expect("read back");
    assert_eq!(&stored, plan);

    let wrong = json!({ "ops": [{ "op": "tick", "id": 1 }, { "op": "tick", "id": 9 }] });
    let answer = planned((&mut state, &services, &spawner), &id, wrong);
    assert!(answer.failed, "no step 9");
    assert_eq!(state.session.get(&id).unwrap().plan.progress(), (0, 3));
}

#[test]
fn resume_s_summary_ends_the_wait_and_its_change_to_the_steps_undoes() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let add = json!({ "ops": [{ "op": "add", "text": "port the tab" }] });
    planned((&mut state, &services, &spawner), &id, add);
    let ask = session::Command::Resume {
        session: id.clone(),
    };
    dispatch(Command::Session(ask), &mut state, &services, &spawner);
    let resumed = json!({ "summary": "The tab is ported.", "ops": [{ "op": "tick", "id": 1 }] });
    let answer = planned((&mut state, &services, &spawner), &id, resumed);
    assert!(!answer.failed, "{}", answer.text);
    let open = state.session.get(&id).expect("open");
    assert!(!open.resuming, "the wait ends when the summary lands");
    let summary = open.plan.summary.as_ref().expect("the summary");
    assert_eq!(summary.text, "The tab is ported.");
    assert_eq!(open.plan.resumed(), Some((1, 0)));

    let undo = crate::plan::Command::Undo {
        session: id.clone(),
    };
    dispatch(Command::Plan(undo), &mut state, &services, &spawner);
    assert_eq!(state.session.get(&id).unwrap().plan.progress(), (0, 1));
}
