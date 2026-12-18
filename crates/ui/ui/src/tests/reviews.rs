//! A session waiting on a cluster write: the ask pane opens beside, its change on the grid, until it is answered.

use groove_controllers::agent_service::Reply;
use groove_controllers::workspace_service::prepare;
use groove_controllers::{AppState, Command, agent};
use groove_gfx::Fonts;
use groove_types::{Approval, ApprovalId, SessionId};

use super::agent::{ask, asking, session_ui};
use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::tests::{ALT, all_texts, click, press, window};
use crate::views::session::View;
use crate::{Focus, Ui};

fn pairs() -> Vec<(String, String, String)> {
    let before = "spec:\n  replicas: 1\n  paused: false\n".to_string();
    let after = "spec:\n  replicas: 3\n  paused: false\n".to_string();
    vec![("kind/paxone/Deployment/api.yaml".into(), before, after)]
}

/// A patch waiting on the selected session, its change read into its own slot.
fn patching() -> AppState {
    let one = ask("ap-1", "kube_patch", "kind · paxone/deployments/api");
    let mut app = asking(vec![one]);
    app.workspace
        .review(&ApprovalId::new("ap-1"), prepare(pairs()));
    app
}

fn settled(app: &AppState, mut ui: Ui) -> Ui {
    ui.settle(app);
    ui
}

fn texts(app: &AppState, ui: &Ui) -> (Vec<String>, crate::hit::Hits) {
    let (frame, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    (all_texts(&frame), hits)
}

/// The ask pane given the keys, as a click on it does.
fn keyed_ask(app: &AppState) -> Ui {
    let mut ui = settled(app, session_ui());
    ui.focus = Focus::Middle;
    ui.session.pick(View::Ask);
    assert_eq!(ui.session.view, View::Ask);
    ui
}

fn refused(sent: &[Command]) -> bool {
    let refuse = |one: &Command| matches!(one, Command::Agent(agent::Command::Refuse { .. }));
    sent.iter().any(refuse)
}

#[test]
fn a_waiting_write_opens_the_ask_pane_beside_and_leaves_the_keys_where_they_were() {
    let app = patching();
    let mut ui = session_ui();
    ui.session.view = View::Overview;
    ui.settle(&app);
    assert_eq!(ui.session.shown(), [View::Overview, View::Ask]);
    assert_eq!(ui.session.view, View::Overview, "the keys stay");
    let (drawn, _) = texts(&app, &ui);
    assert!(drawn.iter().any(|one| one == "replicas"), "{drawn:?}");
}

#[test]
fn diff_keeps_the_worktree_s_change_while_a_write_waits() {
    let app = patching();
    let mut ui = session_ui();
    ui.session.view = View::Diff;
    ui.settle(&app);
    let worktree = groove_controllers::workspace::Slot::Worktree;
    assert_eq!(ui.session.slot_of(View::Diff), worktree);
    let (drawn, _) = texts(&app, &ui);
    let count = drawn.iter().filter(|one| *one == "replicas").count();
    assert_eq!(count, 2, "the write's two sides, in the ask pane alone");
}

#[test]
fn enter_in_the_ask_pane_approves_and_esc_refuses() {
    let app = patching();
    let id = ApprovalId::new("ap-1");
    let mut ui = keyed_ask(&app);
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(
        sent,
        [Command::Agent(agent::Command::Approve { id: id.clone() })]
    );
    let sent = press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert_eq!(sent, [Command::Agent(agent::Command::Refuse { id })]);
}

#[test]
fn esc_in_another_pane_refuses_nothing() {
    let app = patching();
    let mut ui = settled(&app, session_ui());
    ui.focus = Focus::Middle;
    assert_ne!(ui.session.view, View::Ask);
    let sent = press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert!(!refused(&sent), "{sent:?}");
}

#[test]
fn closing_the_ask_pane_refuses_the_write() {
    let app = patching();
    let mut ui = keyed_ask(&app);
    let sent = press(Key::Char('x'), ALT, &mut ui, &app);
    assert!(refused(&sent), "{sent:?}");
    assert!(!ui.session.shows(View::Ask));
}

#[test]
fn once_the_write_is_answered_the_ask_pane_closes() {
    let app = patching();
    let mut ui = keyed_ask(&app);
    let mut answered = app;
    answered.agent = asking(Vec::new()).agent;
    ui.settle(&answered);
    assert!(!ui.session.shows(View::Ask));
    assert_ne!(ui.session.view, View::Ask, "the keys to the pane left");
}

#[test]
fn a_on_the_rail_does_not_approve_the_ask() {
    let app = patching();
    let mut ui = settled(
        &app,
        Ui {
            focus: Focus::Rail,
            ..session_ui()
        },
    );
    let acted = press(Key::Char('a'), Modifiers::default(), &mut ui, &app);
    assert!(acted.is_empty(), "nothing approved: {acted:?}");
}

#[test]
fn the_head_row_s_approve_lets_a_cluster_write_through() {
    let app = patching();
    let mut ui = settled(&app, session_ui());
    let (_, hits) = texts(&app, &ui);
    let id = ApprovalId::new("ap-1");
    let rect = hits.rect_of(&Target::Approve(id.clone())).expect("approve");
    let acted = click(rect, &mut ui, &app, &hits);
    assert_eq!(acted, [Command::Agent(agent::Command::Approve { id })]);
}

#[test]
fn a_write_is_answered_only_once_its_change_is_read() {
    let one = ask("ap-1", "kube_patch", "kind · paxone/deployments/api");
    let app = asking(vec![one]);
    let ui = settled(&app, session_ui());
    let (drawn, hits) = texts(&app, &ui);
    let id = ApprovalId::new("ap-1");
    assert!(hits.rect_of(&Target::Approve(id.clone())).is_none());
    assert!(hits.rect_of(&Target::Refuse(id)).is_none());
    let reading = drawn.iter().any(|one| one == "Reading the change…");
    assert!(reading, "{drawn:?}");
}

#[test]
fn an_exec_ask_shows_its_pod_container_command_and_what_it_is_for() {
    let mut app = asking(Vec::new());
    let payload = serde_json::json!({ "target": "kind · paxone/pods/db-0",
        "container": "postgres", "shown": "psql -c 'select 1'",
        "reason": "Checks the database answers." });
    let approval = Approval {
        id: ApprovalId::new("ex-1"),
        session: SessionId::new("a"),
        op: "kube_exec".into(),
        payload,
    };
    app.agent.queue_named(approval, Reply::new().0);
    let ui = settled(&app, session_ui());
    let (drawn, _) = texts(&app, &ui);
    let has = |text: &str| drawn.iter().any(|one| one.contains(text));
    for one in [
        "postgres",
        "psql -c 'select 1'",
        "Checks the database answers.",
    ] {
        assert!(has(one), "{one}: {drawn:?}");
    }
}

#[test]
fn a_tab_picked_on_the_ask_pane_leaves_it_on_its_ask() {
    let app = patching();
    let mut ui = keyed_ask(&app);
    press(Key::Char('3'), ALT, &mut ui, &app);
    assert_eq!(
        ui.session.view,
        View::Ask,
        "the ask pane shows nothing else"
    );
    assert!(ui.session.shows(View::Ask));
}
