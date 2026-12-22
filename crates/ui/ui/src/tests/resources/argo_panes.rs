//! An Application's diff in one pane beside another view: each pane draws its own, whichever has the keys.

use groove_controllers::workspace::{Command as Workspace, Slot};
use groove_controllers::workspace_service::{Changes, aligned, prepare};
use groove_controllers::{AppState, Command};
use groove_types::{FileDiff, FileStatus, WorktreeId};

use super::argo::failing;
use super::argo_sync::{hit, opened_application};
use super::fixture::runs;
use crate::hit::Target;
use crate::input::Key;
use crate::tests::{ALT_SHIFT, press};
use crate::views::session::View;
use crate::views::session::resources::ObjectView;

fn key() -> (String, String, String) {
    ("staging".into(), "shop".into(), "billing-acc".into())
}

/// How often `text` is drawn.
fn drawn(app: &AppState, ui: &crate::Ui, text: &str) -> usize {
    runs(app, ui).iter().filter(|one| one.text == text).count()
}

/// The Application's Diff open on `pairs`, its pane beside `other`'s.
fn beside(pairs: Vec<(String, String, String)>, other: View) -> (AppState, crate::Ui) {
    let (mut app, mut ui) = opened_application(failing());
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Diff));
    app.workspace.drifted((key(), "1".into()), prepare(pairs));
    ui.session.split(true, &[View::KUBERNETES, other]);
    ui.settle(&app);
    (app, ui)
}

#[test]
fn the_application_s_band_stands_once_when_the_other_pane_takes_the_keys() {
    let drifted = vec![(
        "argo/billing-acc/Deployment/billing-api.yaml".to_string(),
        "replicas: 2\n".to_string(),
        "replicas: 3\n".to_string(),
    )];
    for pairs in [Vec::new(), drifted] {
        let (app, mut ui) = beside(pairs, View::Agent);
        assert_eq!(drawn(&app, &ui, "REFRESH"), 1, "the band once");
        press(Key::Right, ALT_SHIFT, &mut ui, &app);
        assert_eq!(ui.session.view, View::Agent, "the keys on the other pane");
        assert_eq!(drawn(&app, &ui, "REFRESH"), 1, "still once");
    }
}

/// Each focus the frame asks for, applied.
fn focused(app: &mut AppState, ui: &crate::Ui) {
    for one in crate::frame_commands(app, ui, crate::tests::window()) {
        if let Command::Workspace(Workspace::Focus { slot, path }) = one {
            app.workspace.focus_in(slot, path);
        }
    }
}

#[test]
fn the_application_s_diff_and_the_worktree_s_change_each_show_their_own_side_by_side() {
    let drifted = vec![(
        "argo/billing-acc/Deployment/billing-api.yaml".to_string(),
        "replicas: 2\n".to_string(),
        "replicas: 3\n".to_string(),
    )];
    let (mut app, mut ui) = beside(drifted, View::Diff);
    let listed = FileDiff {
        path: "src/alpha.rs".into(),
        added: 1,
        deleted: 1,
        status: FileStatus::Modified,
        staged: Some(false),
    };
    let read = vec![aligned("src/alpha.rs", "alphaold\n", "alphanew\n")];
    let worktree = WorktreeId::new("wt-1");
    app.workspace
        .loaded(worktree, vec![listed], Changes::new(read));
    focused(&mut app, &ui);
    assert_eq!(ui.session.shown(), [View::KUBERNETES, View::Diff]);
    for keys in [View::KUBERNETES, View::Diff] {
        assert_eq!(ui.session.view, keys);
        let said: Vec<String> = runs(&app, &ui).into_iter().map(|one| one.text).collect();
        let has = |text: &str| said.iter().any(|one| one.contains(text));
        assert!(has("alphanew"), "the worktree's change on DIFF: {said:?}");
        assert!(
            has("replicas"),
            "the drift on the Application's diff: {said:?}"
        );
        assert_eq!(app.workspace.diff(Slot::Drift).files.len(), 1);
        press(Key::Right, ALT_SHIFT, &mut ui, &app);
    }
}
