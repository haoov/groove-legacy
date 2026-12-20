//! The Kubernetes tab from the keyboard: the kinds, the list's rows, the open objects.

use super::*;
use crate::Focus;
use crate::grid::key_of;
use crate::input::{Key, Modifiers};
use crate::views::session::resources::ObjectView;

fn key(key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) {
    crate::tests::press(key, mods, ui, app);
}

#[test]
fn the_list_s_rows_walk_and_open_on_describe_or_logs() {
    let (app, mut ui) = listing();
    ui.focus = Focus::Middle;
    let rows = crate::views::session::resources::row_uids(&app, &ui);
    key(Key::Char('j'), Modifiers::default(), &mut ui, &app);
    key(Key::Char('j'), Modifiers::default(), &mut ui, &app);
    assert_eq!(
        ui.session.resources.place.held,
        Some((key_of(&rows[1]), 0, 0))
    );
    for (pressed, view) in [
        (&[Key::Enter][..], ObjectView::Describe),
        (&[Key::Char(','), Key::Char('l')][..], ObjectView::Logs),
    ] {
        ui.session.resources.showing = None;
        for one in pressed {
            key(*one, Modifiers::default(), &mut ui, &app);
        }
        let tab = ui.session.resources.tab().expect("an object opened");
        assert_eq!(tab.view, view, "{pressed:?}");
    }
}

#[test]
fn enter_in_the_list_s_search_stands_on_its_first_row() {
    let (app, mut ui) = listing();
    ui.focus = Focus::Middle;
    (ui.session.resources.finding, ui.session.resources.typing) = (true, true);
    crate::tests::typed("worker", &mut ui, &app);
    key(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(!ui.session.resources.typing);
    let first = key_of("shop/worker-0".to_string());
    assert_eq!(ui.session.resources.place.held, Some((first, 0, 0)));
}

#[test]
fn ctrl_tab_walks_the_open_objects_and_ctrl_w_closes_one() {
    let (app, mut ui) = listing();
    ui.focus = Focus::Middle;
    for _ in 0..2 {
        ui.session.resources.showing = None;
        key(Key::Char('j'), Modifiers::default(), &mut ui, &app);
        key(Key::Enter, Modifiers::default(), &mut ui, &app);
    }
    assert_eq!(ui.session.resources.opened.len(), 2);
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    key(Key::Tab, ctrl, &mut ui, &app);
    assert_eq!(
        ui.session.resources.showing, None,
        "the list after the last"
    );
    key(Key::Tab, ctrl, &mut ui, &app);
    assert_eq!(ui.session.resources.showing, Some(0));
    key(Key::Char('w'), ctrl, &mut ui, &app);
    assert_eq!(ui.session.resources.opened.len(), 1);
}

#[test]
fn y_copies_the_list_s_held_row() {
    let (app, mut ui) = listing();
    ui.focus = Focus::Middle;
    let (_, hits) = drawn(&app, &ui);
    let first = crate::views::session::resources::row_uids(&app, &ui)[0].clone();
    ui.session.resources.place.held = Some((key_of(&first), 0, 0));
    let y = crate::input::Input::Key {
        key: Key::Char('y'),
        mods: Modifiers::default(),
    };
    let copied = handle(y, &mut ui, &app, &hits, window());
    let [Command::Workspace(groove_controllers::workspace::Command::CopyText { text })] =
        &copied[..]
    else {
        panic!("{copied:?}");
    };
    let name = first.rsplit('/').next().unwrap_or_default();
    assert!(text.contains(name) && text.contains("Running"), "{text}");
}

/// Each key sent to the frame drawn; what the last one asked.
fn sent(keys: &[Key], ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let mut asked = Vec::new();
    for key in keys {
        let (_, hits) = drawn(app, ui);
        let mods = Modifiers::default();
        asked = handle(
            crate::input::Input::Key { key: *key, mods },
            ui,
            app,
            &hits,
            window(),
        );
    }
    asked
}

/// `j` until `y` copies `text`; whether it did.
fn walked_to(text: &str, ui: &mut Ui, app: &AppState) -> bool {
    (0..80).any(|_| {
        let copied = sent(&[Key::Char('j'), Key::Char('y')], ui, app);
        let copy = groove_controllers::workspace::Command::CopyText { text: text.into() };
        copied == [Command::Workspace(copy)]
    })
}

#[test]
fn j_walks_the_described_rows_y_copies_a_value_za_folds_and_enter_follows_a_link() {
    use super::fixture::{crashing, lands, link, opened};
    let (mut app, mut ui) = opened();
    let nodes = kind("", "Node", "nodes", false);
    let mut kinds = app.cluster.store.kinds("staging").expect("kinds").to_vec();
    kinds.push(nodes.clone());
    app.cluster.store.set_kinds("staging", kinds);
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    ui.focus = Focus::Middle;
    assert!(
        walked_to("10.2.4.118", &mut ui, &app),
        "y copies the pod ip alone"
    );
    sent(&[Key::Char('z'), Key::Char('a')], &mut ui, &app);
    let summary = crate::views::session::resources::Section::Summary;
    let tab = ui.session.resources.tab().expect("the pod");
    assert!(
        tab.shut.contains(&summary),
        "za folds the section it stands in"
    );
    sent(&[Key::Char('z'), Key::Char('a')], &mut ui, &app);
    assert!(walked_to("node-2", &mut ui, &app), "the node's row");
    sent(&[Key::Enter], &mut ui, &app);
    let shown = ui.session.resources.tab().map(|one| one.link.name.as_str());
    assert_eq!(shown, Some("node-2"), "enter opens the node");
}

#[test]
fn on_schema_za_unfolds_the_held_field_and_a_child_folds_it_back() {
    use super::fixture::{crashing, lands, link, opened};
    let (mut app, mut ui) = opened();
    let pod = link("api-0", pods());
    lands(&mut app, &pod.key(), vec![crashing()]);
    let field = |name: &str, fields| groove_types::SchemaField {
        name: name.into(),
        ty: "object".into(),
        required: false,
        description: String::new(),
        fields,
    };
    let spec = field("spec", vec![field("containers", Vec::new())]);
    app.cluster.store.begin_schema(&pod.context, &pods());
    app.cluster
        .store
        .set_schema(&pod.context, &pods(), Some(vec![spec]));
    ui.session
        .resources
        .tab_mut()
        .expect("the pod")
        .show(ObjectView::Schema);
    ui.focus = Focus::Middle;
    let key = crate::views::session::resources::schema_key("spec");
    let open = |ui: &Ui| {
        let tab = ui.session.resources.tab();
        tab.and_then(|one| one.toggled.get(&key).copied()) == Some(true)
    };
    sent(
        &[Key::Char('j'), Key::Char('z'), Key::Char('a')],
        &mut ui,
        &app,
    );
    assert!(open(&ui), "za unfolds spec");
    sent(
        &[Key::Char('j'), Key::Char('z'), Key::Char('a')],
        &mut ui,
        &app,
    );
    assert!(!open(&ui), "za on containers folds spec");
    let held = ui.session.resources.tab().and_then(|one| one.place.held);
    assert_eq!(held, Some((key_of("spec"), 0, 0)), "and holds it");
}

#[test]
fn s_on_an_application_row_of_the_list_asks_its_sync() {
    let (app, mut ui) = super::argo::listed();
    ui.focus = Focus::Middle;
    sent(
        &[Key::Char('j'), Key::Char(','), Key::Char('s')],
        &mut ui,
        &app,
    );
    let Some(crate::Asking::Row(written)) = ui.asking() else {
        panic!("the sync asked: {:?}", ui.overlay);
    };
    let sync = crate::views::session::resources::Write::Sync { prune: false };
    assert_eq!(
        (written.write, written.link.name.as_str()),
        (sync, "billing-acc")
    );
}
