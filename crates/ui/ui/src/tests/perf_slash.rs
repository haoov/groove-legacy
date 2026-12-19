//! What `/` costs on a long conversation: each key of the query, its frame, the count on Enter, a step with `n`.
//! Run with
//! `cargo test --release -p groove-ui perf_slash -- --ignored --nocapture`.
#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use groove_controllers::AppState;
use groove_gfx::Fonts;

use super::chat::chat_ui;
use super::perf_chat::chatty;
use crate::hit::Hits;
use crate::input::{Input, Key, Modifiers};
use crate::tests::{handle, window};
use crate::{Ui, view};

/// A key on what the last frame drew, then the frame after it: what each took.
fn keyed(
    key: Key,
    (app, ui): (&AppState, &mut Ui),
    hits: &mut Hits,
    fonts: &mut Fonts,
) -> (Duration, Duration) {
    let input = Input::Key {
        key,
        mods: Modifiers::default(),
    };
    let started = Instant::now();
    handle(input, ui, app, hits, window());
    let took = started.elapsed();
    let started = Instant::now();
    *hits = view(app, ui, window(), fonts).1;
    (took, started.elapsed())
}

#[test]
#[ignore]
fn time_a_query_on_the_conversation() {
    crate::grid::sound::unchecked(|| {
        let mut fonts = Fonts::embedded();
        for turns in [100, 1000] {
            let app = chatty(turns);
            let mut ui = chat_ui();
            let mut hits = view(&app, &ui, window(), &mut fonts).1;
            let (opened, _) = keyed(Key::Char('/'), (&app, &mut ui), &mut hits, &mut fonts);
            let typed: Vec<_> = "cache"
                .chars()
                .map(|one| keyed(Key::Char(one), (&app, &mut ui), &mut hits, &mut fonts))
                .collect();
            let (entered, _) = keyed(Key::Enter, (&app, &mut ui), &mut hits, &mut fonts);
            let stepped: Vec<_> = (0..10)
                .map(|_| keyed(Key::Char('n'), (&app, &mut ui), &mut hits, &mut fonts))
                .collect();
            let count = ui.slash.as_ref().map(|one| one.count);
            let query = ui.slash.as_ref().map(|one| one.query.text().to_string());
            let most = |all: &[(Duration, Duration)]| {
                let key = all.iter().map(|one| one.0).max().unwrap_or_default();
                let frame = all.iter().map(|one| one.1).max().unwrap_or_default();
                (key, frame)
            };
            let first = typed[0];
            let (typed, stepped) = (most(&typed[1..]), most(&stepped));
            println!(
                "{turns:>5} turns, {query:?} {count:?}: {opened:>10?} `/`, the first key {:>10?}, \
                 the next at most {:>10?} and a frame {:>10?}, Enter counts in {entered:>10?}, \
                 `n` at most {:>10?} and a frame {:>10?}",
                first.0,
                typed.0,
                typed.1.max(first.1),
                stepped.0,
                stepped.1
            );
        }
    });
}

#[test]
#[ignore]
fn time_the_parts_of_a_full_count() {
    use crate::grid::Pane;
    use crate::views::session::agent_pane::chat::ChatPane;
    use groove_ui_kit::grid::search;
    crate::grid::sound::unchecked(|| {
        let mut fonts = Fonts::embedded();
        let app = chatty(1000);
        let ui = chat_ui();
        let hits = view(&app, &ui, window(), &mut fonts).1;
        let (cols, now) = (ChatPane::laid(&hits).cols, window().now);
        let clock = Instant::now();
        let grid = ChatPane::grid(&app, &ui, cols).expect("the grid");
        let built = clock.elapsed();
        let clock = Instant::now();
        let cold = grid.rows(0..grid.len()).len();
        let cold_took = clock.elapsed();
        let clock = Instant::now();
        let rows = grid.rows(0..grid.len());
        let warm = clock.elapsed();
        for query in ["c", "cache", "nothing"] {
            let clock = Instant::now();
            let mut seeker = search::Seeker::new(query);
            let found: usize = rows
                .iter()
                .map(|(_, row)| seeker.hits(row, (cols, now)).len())
                .sum();
            let matched = clock.elapsed();
            println!(
                "{cold} rows: grid {built:?}, rows laid cold {cold_took:?}, warm {warm:?}, \
                 `{query}` matched on every row {matched:?}, {found} hits"
            );
        }
    });
}
