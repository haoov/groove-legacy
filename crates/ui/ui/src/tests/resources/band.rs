//! The band over a Kubernetes pane is its first pinned row: walked onto, and keyed there.

use groove_controllers::cluster::Command as Cluster;
use groove_controllers::{AppState, Command};

use super::argo::failing;
use super::argo_sync::{hit, opened_application};
use crate::hit::Target;
use crate::views::session::resources::ObjectView;
use crate::{Focus, Ui};

fn key(app: &AppState, ui: &mut Ui, key: char) -> Vec<Command> {
    let metrics = crate::tests::metrics(1920, 1080, 1.0);
    let (_, hits) = crate::view(app, ui, metrics, &mut groove_gfx::Fonts::embedded());
    let pressed = crate::tests::typed_key(key);
    crate::input::handle(pressed, ui, app, &hits, metrics)
}

fn keys(app: &AppState, ui: &mut Ui, pressed: &str) -> Vec<Command> {
    pressed.chars().flat_map(|one| key(app, ui, one)).collect()
}

#[test]
fn gt_and_tab_on_the_band_step_an_object_s_views() {
    let (app, mut ui) = opened_application(failing());
    ui.focus = Focus::Middle;
    let view = |ui: &Ui| ui.session.resources.tab().map(|one| one.view);
    keys(&app, &mut ui, "gt");
    assert_eq!(view(&ui), Some(ObjectView::Diff));
    keys(&app, &mut ui, "gT");
    assert_eq!(view(&ui), Some(ObjectView::Resources));
    keys(&app, &mut ui, "jjjjkkkkkkkk\t");
    assert_eq!(view(&ui), Some(ObjectView::Diff), "tab on the band");
    keys(&app, &mut ui, "⇤");
    assert_eq!(
        view(&ui),
        Some(ObjectView::Resources),
        "shift+tab on the band"
    );
}

#[test]
fn r_and_s_on_an_application_s_band_refresh_it_and_ask_its_sync() {
    let (app, mut ui) = opened_application(failing());
    ui.focus = Focus::Middle;
    key(&app, &mut ui, 'g');
    key(&app, &mut ui, 'g');
    key(&app, &mut ui, ',');
    let sent = key(&app, &mut ui, 'r');
    let refreshed = matches!(
        sent.as_slice(),
        [Command::Cluster(Cluster::ArgoRefresh { hard: false, .. })]
    );
    assert!(refreshed, "{sent:?}");
    key(&app, &mut ui, ',');
    key(&app, &mut ui, 's');
    assert!(ui.overlay.is_some(), "the sync asked");
}

#[test]
fn p_on_the_list_s_band_pins_it_as_its_click_does() {
    let (app, mut ui) = super::listing();
    ui.focus = Focus::Middle;
    let pinned = keys(&app, &mut ui, "jkkkk,p");
    assert!(!pinned.is_empty(), "the band answers p");
    assert_eq!(pinned, hit(&app, &mut ui, Target::ResourcePin));
}
