//! What a frame of a long pod log costs. Run with
//! `cargo test --release -p groove-ui perf_logs -- --ignored --nocapture`.
#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use groove_controllers::AppState;
use groove_controllers::cluster_service::Logged;
use groove_types::{LogKey, LogLine, LogRange, LogSource};

use super::fixture::{crashing, lands, link, opened};
use super::pods;
use crate::Ui;
use crate::hit::Target;
use crate::views::session::resources::ObjectView;

const RUNS: u32 = 20;

fn key() -> LogKey {
    LogKey {
        context: "staging".into(),
        namespace: "shop".into(),
        pod: "api-0".into(),
        source: LogSource::Container("worker".into()),
        previous: false,
        range: LogRange::Since(900),
    }
}

/// `count` lines from `from`: info, a warning every seventh, an error every thirteenth.
pub(super) fn lines(from: usize, count: usize) -> Vec<LogLine> {
    (from..from + count)
        .map(|at| {
            let level = match at {
                at if at % 13 == 0 => "ERROR",
                at if at % 7 == 0 => "WARN",
                _ => "INFO",
            };
            let text = format!("2026-10-09T14:02:09.5Z {level} job {at} done in {at}ms on shard");
            LogLine::read(&text, None)
        })
        .collect()
}

/// The crashing pod's tab on its logs, `count` lines streamed in.
pub(super) fn logged(count: usize) -> (AppState, Ui) {
    let (mut app, mut ui) = opened();
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    let metrics = crate::tests::metrics(1920, 1440, 1.0);
    let mut fonts = groove_gfx::Fonts::embedded();
    let (_, hits) = crate::view(&app, &ui, metrics, &mut fonts);
    let at = hits
        .rect_of(&Target::ResourceView(ObjectView::Logs))
        .expect("the LOGS view");
    crate::tests::pressed(at.x + 2.0, at.y + 2.0, &mut ui, &app, &hits);
    app.cluster.store.logs.lease(&key(), "resource");
    app.cluster
        .store
        .logs
        .apply(&key(), Logged::Lines(lines(0, count)));
    (app, ui)
}

fn timed(mut frame: impl FnMut(u32)) -> Duration {
    crate::views::grid::sound::unchecked(|| {
        frame(0);
        let started = Instant::now();
        for run in 1..=RUNS {
            frame(run);
        }
        started.elapsed() / RUNS
    })
}

#[test]
#[ignore]
fn time_a_long_log() {
    let metrics = crate::tests::metrics(1920, 1440, 1.0);
    let mut fonts = groove_gfx::Fonts::embedded();
    let (mut app, mut ui) = logged(20_000);
    let still = timed(|_| _ = crate::view(&app, &ui, metrics, &mut fonts));
    let page = 1200.0;
    let scrolled = timed(|run| {
        *ui.session.resources.scroll_mut() = 40_000.0 + run as f32 * page;
        _ = crate::view(&app, &ui, metrics, &mut fonts);
    });
    if let Some(tab) = ui.session.resources.tab_mut() {
        tab.logs.following = true;
    }
    let appended = timed(|run| {
        let from = 20_000 + run as usize * 100;
        let batch = Logged::Lines(lines(from, 100));
        app.cluster.store.logs.apply(&key(), batch);
        _ = crate::view(&app, &ui, metrics, &mut fonts);
    });
    println!(
        "20000-line log: still {still:?}, page scrolled {scrolled:?}, 100 appended {appended:?}"
    );
}
