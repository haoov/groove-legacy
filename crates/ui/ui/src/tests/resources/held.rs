//! The row held stays on what it stands for while rows come and go above it.

use groove_controllers::AppState;
use groove_controllers::cluster_service::Followed;
use groove_types::{AppResource, Described, drift_path};

use super::argo::failing;
use super::argo_sync::{managed, opened_application};
use crate::grid::key_of;
use crate::{Asking, Ui};

fn with(names: &[&str]) -> Described {
    let mut object = failing();
    let part = object.app.as_mut().expect("its part");
    part.operation = None;
    let row = |name: &&str| managed("Deployment", name, "OutOfSync", 0);
    part.resources = names.iter().map(row).collect();
    object
}

fn path(one: &AppResource) -> String {
    drift_path(&one.kind, one.namespace.as_deref(), &one.name)
}

/// The names `s` asks a sync for, on the row held.
fn synced(ui: &mut Ui, app: &AppState) -> Vec<String> {
    let none = crate::input::Modifiers::default();
    crate::tests::press(crate::input::Key::Char(','), none, ui, app);
    crate::tests::press(crate::input::Key::Char('s'), none, ui, app);
    let Some(Asking::Row(written)) = ui.asking() else {
        panic!("the sync asked: {:?}", ui.overlay);
    };
    written
        .resources
        .iter()
        .map(|one| one.name.clone())
        .collect()
}

#[test]
fn a_resource_held_stays_held_when_one_comes_above_it_in_its_kind() {
    let object = with(&["api", "web"]);
    let web = path(&object.app.as_ref().expect("its part").resources[1]);
    let (mut app, mut ui) = opened_application(object);
    ui.focus = crate::Focus::Middle;
    let tab = ui.session.resources.tab_mut().expect("its tab");
    tab.place.held = Some((key_of("Deployment"), key_of(web), 0));
    crate::tests::render(&app, &ui, crate::tests::window());
    let link = ui.session.resources.tab().expect("its tab").link.clone();
    let reset = Followed::Reset(vec![with(&["api", "auth", "web"])]);
    app.cluster.store.follows.apply(&link.key(), reset);
    crate::tests::render(&app, &ui, crate::tests::window());
    assert_eq!(synced(&mut ui, &app), ["web"]);
}
