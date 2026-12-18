//! What every grid a test builds holds to: counts that match a fresh count, keys that find their rows.

use std::collections::HashSet;

use super::{Blocks, Grid, counted};

thread_local! {
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `run` with no grid checked, so a timing counts only what a frame does.
pub(crate) fn unchecked<T>(run: impl FnOnce() -> T) -> T {
    OFF.with(|one| one.set(true));
    let out = run();
    OFF.with(|one| one.set(false));
    out
}

/// Panics on rows kept past a change, a size its rows disagree with, or a key two blocks share.
pub(super) fn sound<B: Blocks>(grid: &Grid<B>) {
    if OFF.with(std::cell::Cell::get) {
        return;
    }
    let fresh = counted::count(&grid.blocks, 0, None);
    assert_eq!(grid.counts.keys, fresh.keys, "the kept keys are stale");
    assert_eq!(
        grid.counts.starts, fresh.starts,
        "the kept counts are stale"
    );
    for at in 0..fresh.keys.len() {
        if let Some(lines) = grid.counts.lined(at) {
            lined(grid, at, lines);
            continue;
        }
        let size = fresh.starts[at + 1] - fresh.starts[at];
        let laid: Vec<_> = match fresh.paged(at) {
            true => grid.blocks.page(at, 0..size),
            false => grid.blocks.lines(at),
        };
        let laid: Vec<_> = laid.into_iter().map(super::Row::owned).collect();
        assert_eq!(laid.len(), size, "block {at} sizes itself wrong");
        for page in 0..size.div_ceil(counted::PAGE).max(1) {
            let Some(kept) = grid.counts.kept_rows(at, page) else {
                continue;
            };
            let from = if fresh.paged(at) {
                page * counted::PAGE
            } else {
                0
            };
            assert_eq!(
                kept,
                &laid[from..from + kept.len()],
                "block {at} kept rows its stamp no longer stands for"
            );
        }
    }
    let mut keys = HashSet::new();
    for key in &grid.counts.keys {
        assert!(keys.insert(key), "two blocks are keyed {key}");
    }
    for row in 0..grid.len() {
        let found = grid.key_at(row).and_then(|key| grid.find(key));
        assert_eq!(found, Some(row), "row {row} is not found by its key");
    }
}

/// Every line lined block `at` kept is the line it lays now.
fn lined<B: Blocks>(grid: &Grid<B>, at: usize, lines: &super::lined::Lines) {
    for (id, kept) in lines.laid() {
        let laid = grid.blocks.line_rows(at, id);
        assert_eq!(
            kept,
            &laid[..],
            "line {id} kept rows its stamp no longer stands for"
        );
    }
}
