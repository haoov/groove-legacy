//! The rail keeps each child right under its parent, whatever the child's agent does.

use groove_types::{AgentStatus, ExternalId, SessionActivity, SessionId, Timestamp};

use groove_controllers::agent_service::Agent;

use groove_gfx::Fonts;

use crate::hit::Target;
use crate::tests::{app, click, open, window};

fn family() -> groove_controllers::AppState {
    let mut app = app();
    let mut parent = open("parent", "Maintenance 2026 week 47");
    parent.session.task = Some(ExternalId::new("notion:MAINT-47"));
    parent.state.maintenance = true;
    let mut child = open("child", "VeleroBackupFailed");
    child.state.parent = Some(SessionId::new("parent"));
    app.session.open.insert(0, child);
    app.session.open.push(parent);
    let activity = SessionActivity {
        status: AgentStatus::Working,
        tool: None,
        asks: Vec::new(),
        changed_at: Timestamp::new(0),
        seen_at: None,
    };
    let agent = Agent {
        stream: None,
        permissions: Vec::new(),
        commands: Vec::new(),
        limits: Default::default(),
        windows: Vec::new(),
        chosen: None,
        activity,
        started_at: Timestamp::new(0),
        launch: 0,
    };
    app.agent.agents.push((SessionId::new("child"), agent));
    app
}

#[test]
fn a_working_child_stands_under_its_idle_parent() {
    let app = family();
    let order: Vec<String> = crate::views::rail::shown(&app, &Default::default())
        .into_iter()
        .map(|one| one.session.id.to_string())
        .collect();
    let at = |id: &str| order.iter().position(|one| one == id).expect(id);
    assert_eq!(at("child"), at("parent") + 1, "{order:?}");
}

#[test]
fn a_parent_s_fold_hides_its_children_and_its_row_says_what_they_do() {
    let app = family();
    let mut ui = crate::Ui::default();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let fold = Target::ParentFold(SessionId::new("parent"));
    let caret = hits.rect_of(&fold).expect("the parent's fold");
    click(caret, &mut ui, &app, &hits);
    let shown = crate::views::rail::shown(&app, &ui.rail);
    assert!(shown.iter().all(|one| one.session.id.as_str() != "child"));
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let said = frame.layers()[0]
        .texts
        .iter()
        .any(|run| run.text == "1 child \u{b7} 1 working");
    assert!(said, "the folded parent says it");
    let caret = hits.rect_of(&fold).expect("still there");
    click(caret, &mut ui, &app, &hits);
    let shown = crate::views::rail::shown(&app, &ui.rail);
    assert!(shown.iter().any(|one| one.session.id.as_str() == "child"));
}
