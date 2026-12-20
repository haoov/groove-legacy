//! Long lines wrapped to the width, and the diff following the caret sideways.

use super::*;
use crate::input::{Key, Modifiers};
use groove_controllers::{Command, workspace};
use groove_types::{Caret, Edit, Motion};

/// The file view of `many(200)`, its lines wrapping.
fn wrapping() -> (AppState, Ui) {
    let mut app = many(200);
    let config = r#"{ "git": { "worktree_root": "~/code" }, "ui": { "wrap_code": true } }"#;
    app.config.config = Some(serde_json::from_str(config).expect("a config"));
    let mut ui = on_diff();
    (ui.session.view, ui.focus) = (View::Files, crate::Focus::Middle);
    ui.split.sidebar = 600.0;
    (app, ui)
}

fn to(app: &mut AppState, caret: Caret) {
    let open = app.workspace.active_mut().expect("the open file");
    open.new.edit(&Edit::Move(Motion::To(caret)));
}

#[test]
fn a_long_line_wraps_into_rows_as_wide_as_the_view() {
    let (app, ui) = wrapping();
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    let cols = ui.session.coded().wrapping.cols();
    assert!(cols > 20, "the frame measured the width: {cols}");
    let (starts, _) = crate::views::session::diff::wrapping::wrap_of(&app, &ui).expect("on");
    let line = 199;
    assert_eq!(
        starts[line + 1] - starts[line],
        400usize.div_ceil(cols),
        "400 characters"
    );
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert_eq!(
        hits.extent(crate::hit::Scroller::Across(hits.laid())),
        0.0,
        "nothing to scroll sideways"
    );
}

#[test]
fn down_steps_along_a_wrapped_line_before_the_next_one() {
    let (mut app, mut ui) = wrapping();
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    let cols = ui.session.coded().wrapping.cols();
    to(&mut app, Caret::new(199, 3));
    let moved = crate::tests::press(Key::Down, Modifiers::default(), &mut ui, &app);
    let wanted = Edit::Move(Motion::To(Caret::new(199, cols + 3)));
    assert_eq!(
        moved,
        [Command::Workspace(workspace::Command::Edit(wanted))]
    );
}

#[test]
fn a_click_on_a_wrapped_row_lands_along_its_line() {
    let (app, ui) = wrapping();
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    let (starts, cols) = crate::views::session::diff::wrapping::wrap_of(&app, &ui).expect("on");
    let line = 30;
    assert!(
        starts[line + 1] - starts[line] > 1,
        "line 30 takes two rows"
    );
    let row = starts[line] + 1;
    let (path, at, from) = crate::views::session::diff::line_at(&app, &ui, ui.session.face(), row)
        .expect("a code row");
    assert_eq!((path.as_str(), at, from), ("src/lib.rs", line, cols));
}

#[test]
fn the_diff_follows_the_caret_sideways() {
    let mut app = with_files();
    let long = "y".repeat(300);
    shows(&mut app, "src/lib.rs", "x\n", &format!("x\n{long}\n"));
    let mut ui = on_diff();
    ui.focus = crate::Focus::Middle;
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    to(&mut app, Caret::new(1, 300));
    crate::input::follow(&mut ui, &app, &hits, window());
    assert!(ui.session.across() > 0.0, "the view went along the line");
}

#[test]
fn a_typed_note_wraps_at_the_note_s_width() {
    let pieces = crate::views::session::diff::wrap::pieces("one two three four", 9);
    assert_eq!(
        pieces,
        [(0, 0, 8), (0, 8, 14), (0, 14, 18)],
        "broken after a space"
    );
    let pieces = crate::views::session::diff::wrap::pieces("abcdefghij\nk", 4);
    assert_eq!(pieces, [(0, 0, 4), (0, 4, 8), (0, 8, 10), (1, 0, 1)]);
}

#[test]
fn wrapping_turns_on_from_settings_or_the_palette() {
    let (app, _) = wrapping();
    let labels: Vec<String> = crate::palette::entries(&app)
        .into_iter()
        .map(|one| one.label)
        .collect();
    assert!(
        labels.iter().any(|one| one == "Stop wrapping long lines"),
        "{labels:?}"
    );
    let ui = Ui::default();
    let rows = crate::views::settings::rows::rows(&app, &ui.settings);
    let wrap = rows
        .iter()
        .find(|one| one.label == "wrap long lines")
        .expect("the toggle");
    assert!(matches!(
        wrap.value.first(),
        Some(crate::grid::Field::Toggle { on: true, .. })
    ));
}

/// The wrapped file view scrolled to its end, where line 200 runs over several rows.
fn at_the_end(app: &AppState, ui: &mut Ui) {
    let _ = view(app, ui, window(), &mut Fonts::embedded());
    *ui.session.scroll_mut() = f32::MAX;
}

#[test]
fn a_diagnostic_on_a_wrapped_line_s_first_row_leaves_its_later_rows_alone() {
    let (mut app, mut ui) = wrapping();
    let worktree = app.workspace.worktree.clone().expect("a worktree");
    let key = groove_controllers::workspace_service::ServerKey {
        worktree,
        dir: "/w".into(),
        name: "ty".into(),
    };
    let found = groove_types::Diagnostic {
        start: Caret::new(199, 0),
        end: Caret::new(199, 2),
        severity: groove_types::Severity::Error,
        message: "first row".into(),
        source: None,
        code: None,
    };
    let at = std::path::Path::new("/w/src/lib.rs");
    app.workspace.servers.diagnosed(&key, at, vec![found]);
    at_the_end(&app, &mut ui);
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
}

#[test]
fn a_match_on_a_wrapped_line_s_first_row_leaves_its_later_rows_alone() {
    let (app, mut ui) = wrapping();
    at_the_end(&app, &mut ui);
    crate::tests::press(
        Key::Char('/'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    crate::tests::typed("abab", &mut ui, &app);
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
}

/// The diff of `src/lib.rs`, its second line 300 characters long.
fn long_change(wraps: bool) -> AppState {
    let mut app = with_files();
    let long = "y".repeat(300);
    shows(&mut app, "src/lib.rs", "x\n", &format!("x\n{long}\n"));
    let config = format!(
        r#"{{ "git": {{ "worktree_root": "~/code" }}, "ui": {{ "wrap_code": {wraps} }} }}"#
    );
    app.config.config = Some(serde_json::from_str(&config).expect("a config"));
    app
}

#[test]
fn a_long_changed_line_wraps_in_the_diff_and_a_click_lands_along_it() {
    let app = long_change(true);
    let ui = on_diff();
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    let (starts, cols) = crate::views::session::diff::wrapping::wrap_of(&app, &ui).expect("on");
    let row = app
        .workspace
        .own
        .changes
        .row_of("src/lib.rs", 1)
        .expect("the row");
    assert_eq!(starts[row + 1] - starts[row], 300usize.div_ceil(cols));
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert_eq!(
        hits.extent(crate::hit::Scroller::Across(hits.laid())),
        0.0,
        "nothing to scroll sideways"
    );
    let landed =
        crate::views::session::diff::line_at(&app, &ui, ui.session.face(), starts[row] + 1);
    assert_eq!(landed, Some(("src/lib.rs".to_string(), 1, cols)));
}

#[test]
fn the_diff_wraps_as_the_setting_says_and_a_cluster_write_always() {
    let app = long_change(false);
    let ui = on_diff();
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(crate::views::session::diff::wrapping::wrap_of(&app, &ui).is_none());

    let one = crate::tests::agent::ask("ap-1", "kube_patch", "kind · paxone/deployments/api");
    let mut app = crate::tests::agent::asking(vec![one]);
    let after = format!("spec:\n  image: {}\n", "r".repeat(300));
    let pairs = vec![(
        "kind/paxone/Deployment/api.yaml".into(),
        "spec:\n".into(),
        after,
    )];
    let prepared = groove_controllers::workspace_service::prepare(pairs);
    app.workspace
        .review(&groove_types::ApprovalId::new("ap-1"), prepared);
    let mut ui = crate::tests::agent::session_ui();
    ui.settle(&app);
    ui.session.pick(crate::views::session::View::Ask);
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        crate::views::session::diff::wrapping::wrap_of(&app, &ui).is_some(),
        "a cluster write wraps whatever the setting"
    );
}

#[test]
fn a_wrapped_line_of_wide_characters_never_splits_one_across_two_rows() {
    let (mut app, mut ui) = wrapping();
    ui.focus = crate::Focus::Sidebar;
    let wide = "中".repeat(100);
    shows(&mut app, "src/lib.rs", "x\n", &format!("{wide}\n"));
    let (frame, _) = view(&app, &ui, window(), &mut Fonts::embedded());
    let cols = ui.session.coded().wrapping.cols();
    let (starts, _) = crate::views::session::diff::wrapping::wrap_of(&app, &ui).expect("on");
    assert_eq!(
        starts[1] - starts[0],
        100usize.div_ceil(cols / 2),
        "{cols} cells a row"
    );
    let pieces: Vec<String> = crate::tests::texts_of(&frame)
        .into_iter()
        .filter(|text| text.contains('中'))
        .collect();
    assert_eq!(
        pieces.concat(),
        wide,
        "every character drawn once: {pieces:?}"
    );
    let widest = pieces.iter().map(|one| one.chars().count() * 2).max();
    assert!(widest <= Some(cols), "no row runs past {cols}: {pieces:?}");
}

#[test]
fn down_on_a_wrapped_line_of_wide_characters_keeps_to_its_cell() {
    let (mut app, mut ui) = wrapping();
    let wide = "中".repeat(100);
    shows(&mut app, "src/lib.rs", "x\n", &format!("{wide}\n"));
    let _ = view(&app, &ui, window(), &mut Fonts::embedded());
    let half = ui.session.coded().wrapping.cols() / 2;
    to(&mut app, Caret::new(0, 1));
    let moved = crate::tests::press(Key::Down, Modifiers::default(), &mut ui, &app);
    let wanted = Edit::Move(Motion::To(Caret::new(0, half + 1)));
    assert_eq!(
        moved,
        [Command::Workspace(workspace::Command::Edit(wanted))]
    );
}
