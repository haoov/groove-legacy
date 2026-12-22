//! An Application's sync and refresh from its tab's heading: the sync asked over its diff.

use groove_controllers::Command;
use groove_controllers::cluster::Command as Cluster;

use super::argo::failing;
use super::argo_sync::{hit, opened_application};
use crate::grid::key_of;
use crate::hit::Target;
use crate::views::session::resources::{ObjectView, Write};
use crate::{Asking, Overlay};

fn app() -> (String, String, String) {
    ("staging".into(), "shop".into(), "billing-acc".into())
}

#[test]
fn refresh_runs_at_once_and_changes_nothing_asked() {
    let (app_state, mut ui) = opened_application(failing());
    let sent = hit(&app_state, &mut ui, Target::ArgoRefresh);
    let refresh = Command::Cluster(Cluster::ArgoRefresh {
        app: app(),
        hard: false,
    });
    assert_eq!(sent, [refresh]);
    assert!(ui.overlay.is_none(), "nothing asked");
}

#[test]
fn sync_is_asked_over_the_diff_prune_toggled_on_and_answered_on_the_resources() {
    let (app_state, mut ui) = opened_application(failing());
    hit(&app_state, &mut ui, Target::ArgoSync);
    let view = ui.session.resources.tab().map(|one| one.view);
    assert_eq!(view, Some(ObjectView::Diff), "the diff it would apply");
    let asked = |ui: &crate::Ui| match &ui.overlay {
        Some(Overlay::Asking(Asking::Row(written))) => Some(written.write),
        _ => None,
    };
    assert_eq!(asked(&ui), Some(Write::Sync { prune: false }));
    hit(&app_state, &mut ui, Target::ArgoPrune);
    assert_eq!(asked(&ui), Some(Write::Sync { prune: true }), "prune on");
    let sent = hit(&app_state, &mut ui, Target::Confirm);
    let session = app_state.session.selected.clone().expect("a session");
    let sync = Command::Cluster(Cluster::ArgoSync {
        session,
        app: app(),
        prune: true,
        resources: Vec::new(),
    });
    assert_eq!(sent, [sync]);
    let view = ui.session.resources.tab().map(|one| one.view);
    assert_eq!(view, Some(ObjectView::Resources), "the sync followed there");
}

#[test]
fn an_out_of_sync_row_syncs_its_resource_alone_asked_in_a_popup() {
    let (app_state, mut ui, kind) = super::argo_drift::drifting();
    let row = super::argo_drift::row(&kind, "billing-web");
    let metrics = crate::tests::window();
    let (_, hits) = crate::view(&app_state, &ui, metrics, &mut groove_gfx::Fonts::embedded());
    let at = hits.rect_of(&row).expect("the row drawn");
    let menu = crate::input::Input::Menu {
        x: at.x + at.w / 2.0,
        y: at.y + at.h / 2.0,
    };
    crate::input::handle(menu, &mut ui, &app_state, &hits, metrics);
    let Some(crate::Of::Resource { writes, .. }) = ui.menu().map(|one| one.of.clone()) else {
        panic!("the row's menu");
    };
    let acts: Vec<&str> = writes.iter().map(|one| one.write.act()).collect();
    assert_eq!(acts, ["sync"], "its sync alone");
    hit(&app_state, &mut ui, Target::MenuRow(0));
    let texts: Vec<String> = super::fixture::runs(&app_state, &ui)
        .into_iter()
        .map(|one| one.text)
        .collect();
    let asked = "1 resource of the Application.";
    assert!(texts.iter().any(|one| one == asked), "{texts:?}");
    let sent = hit(&app_state, &mut ui, Target::Confirm);
    let web = groove_controllers::cluster_service::SyncResource {
        group: "apps".into(),
        kind: "Deployment".into(),
        namespace: Some("billing-acc".into()),
        name: "billing-web".into(),
    };
    let sync = Command::Cluster(Cluster::ArgoSync {
        session: app_state.session.selected.clone().expect("a session"),
        app: app(),
        prune: false,
        resources: vec![web],
    });
    assert_eq!(sent, [sync]);
}

#[test]
fn s_on_an_out_of_sync_resource_row_asks_its_sync_alone() {
    let mut object = failing();
    let part = object.app.as_mut().expect("its part");
    part.operation = None;
    part.resources = vec![super::argo_sync::managed(
        "Deployment",
        "billing-api",
        "OutOfSync",
        0,
    )];
    let one = &part.resources[0];
    let path = groove_types::drift_path(&one.kind, one.namespace.as_deref(), &one.name);
    let (app, mut ui) = opened_application(object);
    ui.focus = crate::Focus::Middle;
    let tab = ui.session.resources.tab_mut().expect("its tab");
    let (kind, path) = (key_of("Deployment"), key_of(path));
    tab.place.held = Some((kind, path, 0));
    let none = crate::input::Modifiers::default();
    crate::tests::press(crate::input::Key::Char(','), none, &mut ui, &app);
    crate::tests::press(crate::input::Key::Char('s'), none, &mut ui, &app);
    let Some(Asking::Row(written)) = ui.asking() else {
        panic!("the sync asked: {:?}", ui.overlay);
    };
    let names: Vec<&str> = written
        .resources
        .iter()
        .map(|one| one.name.as_str())
        .collect();
    let sync = Write::Sync { prune: false };
    assert_eq!((written.write, names), (sync, vec!["billing-api"]));
}
