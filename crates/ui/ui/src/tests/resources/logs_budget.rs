//! A long log lays each line once: none on a still frame, only the new ones as lines land or the view scrolls.

use groove_controllers::AppState;
use groove_controllers::cluster_service::Logged;
use groove_types::{LogKey, LogRange, LogSource};

use super::perf_logs::{lines, logged};
use crate::Ui;
use crate::views::session::stream::laid_lines;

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

/// How many lines one frame laid.
fn laid(app: &AppState, ui: &Ui) -> usize {
    let metrics = crate::tests::metrics(1920, 1440, 1.0);
    let before = laid_lines();
    _ = crate::view(app, ui, metrics, &mut groove_gfx::Fonts::embedded());
    laid_lines() - before
}

#[test]
fn a_still_frame_of_a_long_log_lays_no_line() {
    let (app, ui) = logged(5_000);
    assert!(
        laid(&app, &ui) > 0,
        "the first frame lays the lines in sight"
    );
    assert_eq!(laid(&app, &ui), 0);
}

#[test]
fn a_line_landing_while_the_view_follows_lays_that_line_alone() {
    let (mut app, ui) = logged(5_000);
    laid(&app, &ui);
    app.cluster
        .store
        .logs
        .apply(&key(), Logged::Lines(lines(5_000, 1)));
    assert_eq!(laid(&app, &ui), 1);
}

#[test]
fn a_scroll_lays_only_the_lines_new_to_the_sight() {
    let (app, mut ui) = logged(5_000);
    *ui.session.resources.scroll_mut() = 20_000.0;
    laid(&app, &ui);
    let line = crate::tests::metrics(1920, 1440, 1.0).tokens().line;
    *ui.session.resources.scroll_mut() = 20_000.0 + line * 10.0;
    let new = laid(&app, &ui);
    assert!(
        (10..=11).contains(&new),
        "{new} lines laid for 10 rows scrolled"
    );
}
