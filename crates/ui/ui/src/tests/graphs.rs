//! The graphs tab: its charts under one range, a range picked, a chart typed in, one cursor.

use groove_controllers::cluster_service::Read;
use groove_controllers::{AppState, Command, chart};
use groove_types::{Chart, ChartOrigin, ChartRange, Place, Series, SessionId, Timestamp};

use crate::Ui;
use crate::hit::Target;
use crate::input::{Input, Key, Modifiers, handle};
use crate::tests::{app, drawn, hit, press, typed, window};
use crate::views::session::View;
use crate::views::session::graphs::ChartHit;

fn up() -> Chart {
    Chart {
        id: 7,
        title: "Webserver up".into(),
        unit: "pods".into(),
        promql: "sum by (pod) (up)".into(),
        contexts: vec!["kind".into()],
        origin: ChartOrigin::Agent,
        place: groove_types::Place::default_at(),
    }
}

/// Session `a` with one chart, read on `kind`.
fn charted() -> AppState {
    charted_with(1)
}

/// Session `a` with one chart of `pods` series, read on `kind`.
fn charted_with(pods: usize) -> AppState {
    let mut app = app();
    let session = SessionId::new("a");
    app.session
        .get_mut(&session)
        .expect("the fixture's session")
        .charts = vec![up()];
    let now = Timestamp::now();
    let series = |at: usize| Series {
        context: "kind".into(),
        labels: vec![("pod".into(), format!("web-{at}"))],
        points: vec![
            (now.seconds() - 600, 1.0),
            (now.seconds() - 60, 2.0 + at as f64),
        ],
    };
    let read = Read {
        series: (0..pods).map(series).collect(),
        dropped: 0,
    };
    let plot = (session, 7, "kind".to_string());
    let asked = (up().promql, ChartRange::default());
    app.cluster.store.graphs.begin(&plot, &asked.0, asked.1);
    app.cluster.store.graphs.landed(&plot, asked, read, now);
    app
}

fn on_graphs() -> Ui {
    let mut ui = Ui::default();
    ui.session.view = View::Graphs;
    ui
}

#[test]
fn the_graphs_tab_draws_each_chart_under_the_range_they_share() {
    let (texts, hits) = drawn(&charted(), &on_graphs());
    for said in [
        "GRAPHS",
        "LAST",
        "1H",
        "live · 30 s",
        "Webserver up",
        "pods",
    ] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    assert!(hits.rect_of(&Target::Chart(ChartHit::Plot(7))).is_some());
    let (texts, _) = drawn(&app(), &on_graphs());
    assert!(
        texts.iter().any(|one| one.starts_with("No chart yet")),
        "{texts:?}"
    );
}

#[test]
fn a_preset_sets_the_one_range_of_every_chart() {
    let (app, mut ui) = (charted(), on_graphs());
    let asked = hit(&Target::Chart(ChartHit::Last(6 * 3600)), &mut ui, &app);
    let range = ChartRange::Last { seconds: 6 * 3600 };
    let want = chart::Command::Range {
        session: SessionId::new("a"),
        range,
    };
    assert_eq!(asked, [Command::Chart(want)]);
}

#[test]
fn a_chart_is_typed_in_its_form_and_sent_once_whole() {
    let (app, mut ui) = (charted(), on_graphs());
    hit(&Target::Chart(ChartHit::New), &mut ui, &app);
    typed("Errors", &mut ui, &app);
    let refused = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(refused.is_empty(), "no query yet");
    assert!(
        ui.session
            .graphs
            .form
            .as_ref()
            .and_then(|f| f.refused.as_ref())
            .is_some()
    );
    let tab = |ui: &mut Ui| press(Key::Tab, Modifiers::default(), ui, &app);
    tab(&mut ui);
    typed("sum(rate(errors[5m]))", &mut ui, &app);
    tab(&mut ui);
    tab(&mut ui);
    typed("kind, staging", &mut ui, &app);
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let [Command::Chart(chart::Command::Add { chart, .. })] = sent.as_slice() else {
        panic!("not an add: {sent:?}");
    };
    assert_eq!(chart.title, "Errors");
    assert_eq!(chart.promql, "sum(rate(errors[5m]))");
    assert_eq!(chart.contexts, ["kind", "staging"]);
    assert_eq!(chart.origin, ChartOrigin::User);
    assert!(ui.session.graphs.form.is_none());
}

#[test]
fn the_pointer_over_a_chart_moves_the_one_cursor_and_its_tip_reads_the_series() {
    let (app, mut ui) = (charted(), on_graphs());
    let (_, hits) = drawn(&app, &ui);
    let area = hits
        .rect_of(&Target::Chart(ChartHit::Plot(7)))
        .expect("the plot");
    let at = Input::Move {
        x: area.x + area.w - 2.0,
        y: area.y + area.h / 2.0,
    };
    let Input::Move { x, y } = at else {
        unreachable!()
    };
    crate::input::hover(&mut ui, &hits, x, y);
    handle(at, &mut ui, &app, &hits, window());
    assert!(ui.session.graphs.cursor.is_some());
    let (frame, _) = crate::view(&app, &ui, window(), &mut groove_gfx::Fonts::embedded());
    let tip = frame.layers().iter().flat_map(|layer| &layer.texts);
    assert!(
        tip.into_iter().any(|one| one.text == "2 pods"),
        "the tip reads the value"
    );
    let away = Input::Move { x: 0.0, y: 0.0 };
    handle(away, &mut ui, &app, &hits, window());
    assert!(ui.session.graphs.cursor.is_none());
}

#[test]
fn a_card_carried_by_its_head_or_its_corner_lands_on_the_cells_under_the_pointer() {
    let (app, mut ui) = (charted(), on_graphs());
    let (_, hits) = drawn(&app, &ui);
    let rect = |target: ChartHit| hits.rect_of(&Target::Chart(target)).expect("drawn");
    let (head, grid, corner) = (
        rect(ChartHit::Grab(7)),
        rect(ChartHit::Grid),
        rect(ChartHit::Size(7)),
    );
    let session = SessionId::new("a");
    crate::tests::pressed(head.x + 4.0, head.y + 4.0, &mut ui, &app, &hits);
    crate::tests::drag_at(
        head.x + 4.0 + grid.w / 2.0,
        head.y + 4.0,
        &mut ui,
        &app,
        &hits,
    );
    let moved = crate::tests::release(&mut ui, &app, &hits);
    let place = Place {
        x: 6,
        y: 0,
        w: 6,
        h: 14,
    };
    let want = chart::Command::Place {
        session: session.clone(),
        places: vec![(7, place)],
    };
    assert_eq!(moved, [Command::Chart(want)]);

    let (x, y) = (corner.x + corner.w / 2.0, corner.y + corner.h / 2.0);
    crate::tests::pressed(x, y, &mut ui, &app, &hits);
    crate::tests::drag_at(x + grid.w / 4.0, y + head.h * 4.0, &mut ui, &app, &hits);
    let sized = crate::tests::release(&mut ui, &app, &hits);
    let [Command::Chart(chart::Command::Place { places, .. })] = sized.as_slice() else {
        panic!("not a place: {sized:?}");
    };
    let (_, at) = places[0];
    assert_eq!((at.x, at.y, at.w), (0, 0, 9), "three columns wider");
    assert!(at.h > 14, "taller: {at:?}");
    let still = crate::tests::release(&mut ui, &app, &hits);
    assert!(still.is_empty(), "nothing held, nothing placed");
}

#[test]
fn a_click_selects_a_chart_whose_lines_the_sidebar_reads_and_a_line_hovered_there_is_lit() {
    let (app, mut ui) = (charted(), on_graphs());
    let (texts, hits) = drawn(&app, &ui);
    assert!(
        texts.iter().any(|one| one.starts_with("Click a chart")),
        "{texts:?}"
    );
    let area = hits
        .rect_of(&Target::Chart(ChartHit::Plot(7)))
        .expect("the plot");
    crate::tests::click(area, &mut ui, &app, &hits);
    crate::tests::release(&mut ui, &app, &hits);
    assert_eq!(ui.session.graphs.selected, Some(7));
    let (texts, hits) = drawn(&app, &ui);
    assert!(
        texts.iter().any(|one| one == "LAST"),
        "the last value without a cursor: {texts:?}"
    );
    assert!(texts.iter().any(|one| one == "2 pods"), "{texts:?}");
    let line = hits
        .rect_of(&Target::Chart(ChartHit::Line(7, 0)))
        .expect("its line in the sidebar");
    crate::input::hover(&mut ui, &hits, line.x + 2.0, line.y + 2.0);
    assert_eq!(ui.hover, Some(Target::Chart(ChartHit::Line(7, 0))));
}

#[test]
fn the_tip_reads_its_ten_highest_lines_over_every_card_and_the_sidebar_reads_them_in_the_same_order()
 {
    let (app, mut ui) = (charted_with(12), on_graphs());
    let (_, hits) = drawn(&app, &ui);
    let area = hits
        .rect_of(&Target::Chart(ChartHit::Plot(7)))
        .expect("the plot");
    let (x, y) = (area.x + area.w - 2.0, area.y + area.h / 2.0);
    crate::input::hover(&mut ui, &hits, x, y);
    handle(Input::Move { x, y }, &mut ui, &app, &hits, window());
    let (frame, _) = crate::view(&app, &ui, window(), &mut groove_gfx::Fonts::embedded());
    let layer_of = |said: &str| {
        let layers = frame.layers().iter().enumerate();
        let mut found = layers.filter(|(_, one)| one.texts.iter().any(|run| run.text == said));
        found.next().map(|(at, _)| at)
    };
    let more = layer_of("2 more").expect("the lines past ten, counted");
    assert!(
        more > layer_of("Webserver up").expect("the card"),
        "over the cards"
    );
    let values: Vec<&str> = frame.layers()[more]
        .texts
        .iter()
        .map(|run| run.text.as_str())
        .filter(|one| one.ends_with(" pods"))
        .collect();
    let highest: Vec<String> = (4..=13).rev().map(|at| format!("{at} pods")).collect();
    assert_eq!(values, highest, "the ten highest, highest first");

    ui.session.graphs.selected = Some(7);
    let (texts, _) = drawn(&app, &ui);
    let at = |said: &str| texts.iter().position(|one| one == said).expect(said);
    assert!(
        at("13 pods") < at("12 pods") && at("3 pods") < at("2 pods"),
        "the sidebar in the same order"
    );
}
