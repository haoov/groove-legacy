//! The skills the palette offers a session, converting to a task once a source.

use groove_controllers::AppState;
use groove_types::Timestamp;

use crate::palette::entries;
use crate::tests::agent::sourced;

/// The fixture's session, with the skills it can be sent.
fn offering(skills: Vec<groove_types::Skill>) -> groove_controllers::AppState {
    let mut app = crate::tests::agent::asking(Vec::new());
    app.skill.skills = skills;
    app
}

fn skill(name: &str, label: &str, bound: Option<bool>) -> groove_types::Skill {
    groove_types::Skill {
        id: format!("groove:{name}"),
        plugin: "groove".into(),
        name: name.into(),
        description: "What it does.".into(),
        hint: String::new(),
        label: label.into(),
        bound,
        resources: Vec::new(),
        editable: false,
        enabled: true,
        changed_at: Timestamp::new(0),
    }
}

/// The palette's skill rows, by their label.
fn offered(app: &AppState) -> Vec<String> {
    let skills = entries(app).into_iter().filter(|one| one.group == "Skills");
    skills.map(|one| one.label).collect()
}

#[test]
fn binding_files_in_each_source_that_is_set_up() {
    let app = sourced(
        offering(vec![skill("bind-task", "bind a task", None)]),
        true,
        true,
    );
    let offered = offered(&app);
    assert_eq!(
        offered,
        ["bind a task in GitHub", "bind a task in Notion"],
        "{offered:?}"
    );
}

#[test]
fn filing_a_task_and_sharing_a_fact_stay_off_the_palette() {
    let app = sourced(
        offering(vec![
            skill("create-task", "create task", None),
            skill("promote-fact", "share a fact", None),
            skill("bind-task", "bind a task", None),
        ]),
        true,
        true,
    );
    let offered = offered(&app);
    assert_eq!(offered.len(), 2, "two sources, one skill: {offered:?}");
    assert!(
        offered.iter().all(|one| one.starts_with("bind a task in ")),
        "{offered:?}"
    );
}

#[test]
fn one_source_files_without_naming_it() {
    let app = sourced(
        offering(vec![skill("bind-task", "bind a task", None)]),
        false,
        true,
    );
    assert_eq!(offered(&app), ["bind a task"]);
}

#[test]
fn a_session_with_no_task_is_offered_the_unbound_skills() {
    let app = offering(vec![
        skill("save-task", "save task", Some(true)),
        skill("bind-task", "bind a task", Some(false)),
    ]);
    assert_eq!(offered(&app), ["bind a task"], "no task to save");
}
