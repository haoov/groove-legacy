//! A pod's logs: the stream its view asks for, its lines drawn by level, and following them.

use groove_controllers::cluster::Command as Cluster;
use groove_controllers::cluster_service::Logged;
use groove_controllers::{AppState, Command};
use groove_types::{LogKey, LogLine, LogRange, LogSource};

use super::fixture::{crashing, lands, link, opened, runs, wheel};
use super::pods;
use crate::Ui;
use crate::hit::Target;
use crate::tests::{click, typed, window};
use crate::views::session::resources::ObjectView;

fn worker(previous: bool, range: LogRange) -> LogKey {
    LogKey {
        context: "staging".into(),
        namespace: "shop".into(),
        pod: "api-0".into(),
        source: LogSource::Container("worker".into()),
        previous,
        range,
    }
}

/// The crashing pod read, its tab on its logs view.
fn on_logs() -> (AppState, Ui) {
    let (mut app, mut ui) = opened();
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Logs));
    (app, ui)
}

/// A click on what was drawn for `target`.
fn hit(app: &AppState, ui: &mut Ui, target: Target) -> Vec<Command> {
    let hits = seen(app, ui);
    let at = hits.rect_of(&target);
    let at = at.unwrap_or_else(|| panic!("{target:?} drawn"));
    click(at, ui, app, &hits)
}

fn seen(app: &AppState, ui: &Ui) -> crate::Hits {
    let metrics = crate::tests::metrics(1920, 1080, 1.0);
    crate::view(app, ui, metrics, &mut groove_gfx::Fonts::embedded()).1
}

fn asks(app: &AppState, ui: &Ui, key: LogKey) -> bool {
    let follow = Cluster::FollowLogs {
        reader: "resource".into(),
        key: Box::new(key),
    };
    crate::frame_commands(app, ui, window()).contains(&Command::Cluster(follow))
}

#[test]
fn the_logs_view_asks_for_the_pod_s_first_container_and_its_previous_run_on_a_click() {
    let (app, mut ui) = on_logs();
    assert!(asks(&app, &ui, worker(false, LogRange::Since(900))));
    let texts: Vec<String> = runs(&app, &ui).into_iter().map(|one| one.text).collect();
    assert!(
        texts.iter().any(|one| one == "opening the logs…"),
        "{texts:?}"
    );
    hit(&app, &mut ui, Target::LogPrevious(true));
    assert!(asks(&app, &ui, worker(true, LogRange::Since(900))));
}

#[test]
fn lines_draw_by_level_follow_the_end_pause_under_the_wheel_and_find_through_the_editor() {
    let (mut app, mut ui) = on_logs();
    let key = worker(false, LogRange::Since(900));
    app.cluster.store.logs.lease(&key, "resource");
    let mut lines: Vec<LogLine> = (0..199)
        .map(|at| LogLine::read(&format!("2026-10-09T14:02:09.5Z INFO job {at} done"), None))
        .collect();
    lines.push(LogLine::read(
        "2026-10-09T14:02:10Z ERROR db unreachable",
        None,
    ));
    app.cluster.store.logs.apply(&key, Logged::Lines(lines));
    let drawn = runs(&app, &ui);
    let styles = groove_ui_kit::base::style::Styles::new(app.config.theme(), window().tokens());
    let error = drawn
        .iter()
        .find(|one| one.text.contains("ERROR db unreachable"));
    let red = styles.syntax(groove_types::Capture::Error);
    assert_eq!(
        error.map(|one| one.style.color),
        Some(red),
        "the last line, in red"
    );
    let rows = seen(&app, &ui).rect_of(&Target::Code).expect("the lines");
    wheel(&app, &mut ui, (rows.x + 40.0, rows.y + 40.0), (0.0, 120.0));
    let tab = ui.session.resources.tab().expect("the tab");
    assert!(!tab.logs.following, "the wheel up pauses");
    seen(&app, &ui);
    let texts = runs(&app, &ui).into_iter().map(|one| one.text);
    let below: Vec<String> = texts.filter(|one| one.contains("lines below")).collect();
    assert!(
        below.len() == 1 && below[0] != "↓ 0 lines below",
        "the lines under the sight counted: {below:?}"
    );
    hit(&app, &mut ui, Target::LogFollow);
    assert!(
        ui.session
            .resources
            .tab()
            .is_some_and(|one| one.logs.following)
    );
    crate::tests::press(
        crate::input::Key::Char('/'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    let asked = typed("unreachable", &mut ui, &app);
    let found = ui.session.find.as_ref().map_or(0, |find| find.hits.len());
    assert_eq!(found, 1);
    let caret = |one: &Command| matches!(one, Command::Cluster(Cluster::LogCaret { .. }));
    assert!(asked.iter().any(caret), "{asked:?}");
}

#[test]
fn a_range_picked_opens_the_stream_again_from_there() {
    let (app, mut ui) = on_logs();
    hit(&app, &mut ui, Target::LogRange);
    hit(&app, &mut ui, Target::MenuRow(3));
    assert!(asks(&app, &ui, worker(false, LogRange::Since(21_600))));
    let texts: Vec<String> = runs(&app, &ui).into_iter().map(|one| one.text).collect();
    assert!(texts.iter().any(|one| one == "LAST 6H"), "{texts:?}");
}

#[test]
fn the_logs_view_s_menu_pins_a_second_pane_of_the_object_to_its_logs() {
    use crate::views::session::View;
    let (app, mut ui) = on_logs();
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Describe));
    let hits = seen(&app, &ui);
    let logs = hits
        .rect_of(&Target::ResourceView(ObjectView::Logs))
        .expect("the LOGS view");
    let menu = crate::input::Input::Menu {
        x: logs.x + logs.w / 2.0,
        y: logs.y + logs.h / 2.0,
    };
    let metrics = crate::tests::metrics(1920, 1080, 1.0);
    crate::input::handle(menu, &mut ui, &app, &hits, metrics);
    hit(&app, &mut ui, Target::MenuRow(0));
    ui.settle(&app);
    let pinned = View::Kubernetes(Some(ObjectView::Logs));
    assert_eq!(ui.session.shown(), [View::KUBERNETES, pinned]);
    assert!(
        asks(&app, &ui, worker(false, LogRange::Since(900))),
        "the stream read while the pinned pane shows, the object on describe"
    );
    let texts: Vec<String> = runs(&app, &ui).into_iter().map(|one| one.text).collect();
    let views = texts.iter().filter(|one| *one == "DESCRIBE").count();
    assert_eq!(
        views, 2,
        "both panes draw the object with its views: {texts:?}"
    );

    hit(&app, &mut ui, Target::Half(View::KUBERNETES));
    assert_eq!(ui.session.view, View::KUBERNETES);
    ui.session.pick(pinned);
    let hits = seen(&app, &ui);
    let yaml = hits
        .rect_of(&Target::Half(pinned))
        .expect("the pinned pane");
    crate::tests::pressed(yaml.x + 4.0, yaml.y + 4.0, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, pinned);
}

#[test]
fn k_from_the_first_line_walks_onto_the_rows_over_the_log_and_j_comes_back() {
    use crate::input::{Key, Modifiers};
    use crate::views::session::stream::banded;
    let (mut app, mut ui) = on_logs();
    let key = worker(false, LogRange::Since(900));
    app.cluster.store.logs.lease(&key, "resource");
    let lines = (0..50).map(|at| LogLine::read(&format!("2026-10-09T14:02:09Z INFO {at}"), None));
    app.cluster
        .store
        .logs
        .apply(&key, Logged::Lines(lines.collect()));
    seen(&app, &ui);
    let held = |ui: &Ui| ui.session.resources.tab().and_then(|one| one.place.held);
    let k = |ui: &mut Ui| crate::tests::press(Key::Char('k'), Modifiers::default(), ui, &app);
    k(&mut ui);
    assert!(
        banded(held(&ui)),
        "k from the first line holds the bar over it"
    );
    seen(&app, &ui);
    k(&mut ui);
    let band = held(&ui).expect("a row held");
    assert_eq!(band.1, 0, "k again holds the object's band");
    seen(&app, &ui);
    for one in ['g', 't'] {
        crate::tests::press(Key::Char(one), Modifiers::default(), &mut ui, &app);
    }
    assert_ne!(
        ui.session.object_view(),
        Some(ObjectView::Logs),
        "gt picks the next view"
    );
    hit(&app, &mut ui, Target::ResourceView(ObjectView::Logs));
    ui.session.resources.opened[0].place.held = Some((crate::views::session::stream::HEAD, 0, 1));
    seen(&app, &ui);
    crate::tests::press(Key::Char('j'), Modifiers::default(), &mut ui, &app);
    assert!(!banded(held(&ui)), "j from the bar goes back to the lines");
}
