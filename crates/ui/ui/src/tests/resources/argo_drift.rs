//! An Application's diff view: its drift read from Argo CD and drawn as the diff draws a change.

use groove_controllers::Command;
use groove_controllers::workspace::Command as Workspace;
use groove_controllers::workspace_service::prepare;

use super::argo::failing;
use super::argo_sync::{hit, opened_application};
use super::fixture::runs;
use crate::hit::Target;
use crate::tests::window;
use crate::views::session::resources::ObjectView;

fn key() -> (String, String, String) {
    ("staging".into(), "shop".into(), "billing-acc".into())
}

fn texts(app: &groove_controllers::AppState, ui: &crate::Ui) -> Vec<String> {
    runs(app, ui).into_iter().map(|one| one.text).collect()
}

#[test]
fn the_diff_view_reads_the_drift_and_draws_it_as_a_change() {
    let (mut app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    let asked = crate::frame_commands(&app, &ui, window());
    let show = Command::Workspace(Workspace::ShowDrift {
        app: key(),
        at: "1".into(),
    });
    assert!(asked.contains(&show), "{asked:?}");
    assert!(
        texts(&app, &ui)
            .iter()
            .any(|one| one.starts_with("reading the drift"))
    );

    let path = "argo/billing-acc/Deployment/billing-api.yaml".to_string();
    let pairs = vec![(path, "replicas: 2\n".into(), "replicas: 3\n".into())];
    app.workspace.drifted((key(), "1".into()), prepare(pairs));
    let shown = texts(&app, &ui);
    assert!(
        shown.iter().any(|text| text == "billing-api.yaml"),
        "{shown:?}"
    );
    let runs = |run: &str| shown.iter().filter(|text| *text == run).count();
    assert_eq!(runs("replicas"), 2, "both sides drawn: {shown:?}");
    assert!(runs("2") >= 1 && runs("3") >= 1, "{shown:?}");
    let asked = crate::frame_commands(&app, &ui, window());
    assert!(
        !asked.contains(&show),
        "a drift shown at its version is not read again"
    );

    hit(&app, &mut ui, Target::ResourceView(ObjectView::Resources));
    let asked = crate::frame_commands(&app, &ui, window());
    assert!(
        asked.contains(&Command::Workspace(Workspace::LeaveDrift)),
        "{asked:?}"
    );
}

#[test]
fn an_application_with_nothing_differing_says_it_is_in_sync() {
    let (mut app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    app.workspace
        .drifted((key(), "1".into()), prepare(Vec::new()));
    let shown = texts(&app, &ui);
    assert!(
        shown.iter().any(|one| one.starts_with("in sync")),
        "{shown:?}"
    );
}

/// Deployments served on the Application's context, so its rows link to their objects.
fn served(app: &mut groove_controllers::AppState) -> groove_types::KubeKind {
    let deployments = super::kind("apps", "Deployment", "deployments", true);
    let mut kinds = app.cluster.store.kinds("staging").expect("kinds").to_vec();
    kinds.push(deployments);
    app.cluster.store.set_kinds("staging", kinds);
    let served = app.cluster.store.served("staging", "apps", "Deployment");
    served.expect("deployments served")
}

fn deployed(name: &str) -> groove_types::AppResource {
    let mut one = super::argo_sync::managed("Deployment", name, "OutOfSync", 0);
    one.group = "apps".into();
    one
}

/// The Application with two Deployments out of sync, its tab open, Deployments served.
pub(super) fn drifting() -> (
    groove_controllers::AppState,
    crate::Ui,
    groove_types::KubeKind,
) {
    let mut object = failing();
    let part = object.app.as_mut().expect("its part");
    part.operation = None;
    part.destination.server = Some("https://kubernetes.default.svc".into());
    part.resources = vec![deployed("billing-api"), deployed("billing-web")];
    let (mut app, ui) = opened_application(object);
    let kind = served(&mut app);
    (app, ui, kind)
}

pub(super) fn row(kind: &groove_types::KubeKind, name: &str) -> Target {
    let link = crate::views::session::resources::Link {
        context: "staging".into(),
        kind: kind.clone(),
        namespace: Some("billing-acc".into()),
        name: name.into(),
    };
    let path = groove_types::drift_path("Deployment", Some("billing-acc"), name);
    Target::ResourceDrift(path, Some(Box::new(link)))
}

#[test]
fn a_row_out_of_sync_opens_its_drift_and_lands_on_its_file() {
    let (mut app, mut ui, kind) = drifting();
    hit(&app, &mut ui, row(&kind, "billing-web"));
    let tab = ui.session.resources.tab().expect("its tab");
    assert_eq!(tab.view, ObjectView::Diff);
    let pairs = ["billing-api", "billing-web"].map(|name| {
        let path = groove_types::drift_path("Deployment", Some("billing-acc"), name);
        (
            path,
            "replicas: 2\n".to_string(),
            "replicas: 3\n".to_string(),
        )
    });
    app.workspace
        .drifted((key(), "1".into()), prepare(pairs.to_vec()));
    let web = pairs[1].0.clone();
    let focus = Command::Workspace(Workspace::Focus {
        slot: groove_controllers::workspace::Slot::Drift,
        path: Some(web.clone()),
    });
    let asked = crate::frame_commands(&app, &ui, window());
    assert!(asked.contains(&focus), "the row's file focused: {asked:?}");
    app.workspace
        .focus_in(groove_controllers::workspace::Slot::Drift, Some(web));
    let hits = crate::hit::Hits::default();
    crate::input::land(&mut ui, &app, &hits, window());
    let tab = ui.session.resources.tab().expect("its tab");
    assert!(tab.argo.landing.is_none(), "the file waited for is reached");
}

#[test]
fn a_row_of_the_application_offers_the_skills_of_its_kind() {
    let (mut app, mut ui, kind) = drifting();
    app.skill.skills = vec![super::skilled::skill("investigate", &["*"])];
    let metrics = crate::tests::metrics(1920, 1080, 1.0);
    let (_, hits) = crate::view(&app, &ui, metrics, &mut groove_gfx::Fonts::embedded());
    let rect = hits.rect_of(&row(&kind, "billing-api")).expect("its row");
    let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    crate::input::handle(
        crate::input::Input::Menu { x, y },
        &mut ui,
        &app,
        &hits,
        window(),
    );
    let Some(crate::Of::Resource { offered, .. }) = ui.menu().map(|one| one.of.clone()) else {
        panic!("a skills menu");
    };
    assert_eq!(offered[0].id, "groove:investigate");
    let told = offered[0].args.as_deref().unwrap_or_default();
    assert!(told.contains("name: billing-api"), "{told}");
}

#[test]
fn off_the_hub_the_views_say_so_and_read_nothing() {
    let (mut app, mut ui) = opened_application(failing());
    let off = groove_types::ClusterChange::ArgoHub(false);
    app.config.change_cluster("staging", off);
    let said = "no context is the Argo CD hub: mark one in Settings › Clusters";
    let resources = texts(&app, &ui);
    assert!(
        resources
            .iter()
            .any(|one| one == &format!("no health: {said}")),
        "{resources:?}"
    );
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    assert!(texts(&app, &ui).iter().any(|one| one == said));
    let asked = crate::frame_commands(&app, &ui, window());
    let reads = asked.iter().any(|one| {
        matches!(
            one,
            Command::Workspace(Workspace::ShowDrift { .. })
                | Command::Cluster(groove_controllers::cluster::Command::FollowArgo { .. })
        )
    });
    assert!(!reads, "{asked:?}");
}

#[test]
fn a_cluster_write_waiting_leaves_the_application_s_diff_its_drift() {
    let (mut app, mut ui) = opened_application(failing());
    let pair = (
        "kind/billing-acc/Deployment/billing-api.yaml".to_string(),
        String::new(),
        "a: 1\n".to_string(),
    );
    let write = groove_types::ApprovalId::new("ap-1");
    app.workspace.review(&write, prepare(vec![pair]));
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    let show = Command::Workspace(Workspace::ShowDrift {
        app: key(),
        at: "1".into(),
    });
    let asked = crate::frame_commands(&app, &ui, window());
    assert!(asked.contains(&show), "{asked:?}");
    let path = "argo/billing-acc/Deployment/billing-web.yaml".to_string();
    let drifted = (path, "replicas: 2\n".into(), "replicas: 3\n".into());
    app.workspace
        .drifted((key(), "1".into()), prepare(vec![drifted]));
    let shown = texts(&app, &ui);
    assert!(
        shown.iter().any(|one| one == "billing-web.yaml"),
        "{shown:?}"
    );
    assert!(
        !shown.iter().any(|one| one == "billing-api.yaml"),
        "{shown:?}"
    );
    assert_eq!(
        app.workspace.reviewed(),
        Some("ap-1"),
        "the write still waits"
    );
}

#[test]
fn the_sidebar_lists_the_drifted_resources_and_a_click_shows_one() {
    let (mut app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    let path = |name: &str| format!("argo/billing-acc/Deployment/{name}.yaml");
    let pairs = vec![
        (
            path("billing-api"),
            "replicas: 2\n".into(),
            "replicas: 3\n".into(),
        ),
        (
            path("billing-web"),
            "replicas: 1\n".into(),
            "replicas: 4\n".into(),
        ),
    ];
    app.workspace.drifted((key(), "1".into()), prepare(pairs));
    let mut fonts = groove_gfx::Fonts::embedded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut fonts);
    let row = hits
        .rect_of(&Target::File(path("billing-web")))
        .expect("the second resource in the sidebar");
    let asked = crate::tests::click(row, &mut ui, &app, &hits);
    let focus = Workspace::Focus {
        slot: groove_controllers::workspace::Slot::Drift,
        path: Some(path("billing-web")),
    };
    assert!(asked.contains(&Command::Workspace(focus)), "{asked:?}");
}

#[test]
fn the_wheel_scrolls_the_drifted_resources_in_the_sidebar() {
    let (mut app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    let pairs = (0..80)
        .map(|n| {
            let path = format!("argo/billing-acc/ConfigMap/cm-{n:02}.yaml");
            (path, "a: 1\n".into(), "a: 2\n".into())
        })
        .collect();
    app.workspace.drifted((key(), "1".into()), prepare(pairs));
    let mut fonts = groove_gfx::Fonts::embedded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut fonts);
    let first = Target::File("argo/billing-acc/ConfigMap/cm-00.yaml".into());
    let row = hits.rect_of(&first).expect("the first resource");
    let wheel = crate::input::Input::Scroll {
        x: row.x + 10.0,
        y: row.y + 10.0,
        delta: crate::input::Delta::Pixels {
            across: 0.0,
            down: -120.0,
        },
    };
    crate::input::handle(wheel, &mut ui, &app, &hits, window());
    assert!(ui.offset(crate::hit::Scroller::Files) > 0.0);
}

#[test]
fn alt_brackets_step_through_the_open_object_s_views() {
    let (app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Resources));
    let alt = crate::tests::ALT;
    crate::tests::press(crate::input::Key::Char(']'), alt, &mut ui, &app);
    assert_eq!(ui.session.object_view(), Some(ObjectView::Diff));
    crate::tests::press(crate::input::Key::Char('['), alt, &mut ui, &app);
    crate::tests::press(crate::input::Key::Char('['), alt, &mut ui, &app);
    assert_eq!(ui.session.object_view(), Some(ObjectView::Yaml));
}
