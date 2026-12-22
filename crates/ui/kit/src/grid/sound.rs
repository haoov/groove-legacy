//! What every grid a test builds holds to: counts that match a fresh count, keys that find their rows.

use std::collections::HashSet;

use super::{Blocks, Grid, counted};

thread_local! {
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CHECKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a check lays the rows asked for now, not a frame.
pub fn checking() -> bool {
    CHECKING.with(std::cell::Cell::get)
}

/// `run` with no grid checked, so a timing counts only what a frame does.
pub fn unchecked<T>(run: impl FnOnce() -> T) -> T {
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
    CHECKING.with(|one| one.set(true));
    checked(grid);
    CHECKING.with(|one| one.set(false));
}

fn checked<B: Blocks>(grid: &Grid<B>) {
    let fresh = counted::count(&grid.blocks, 0, None);
    assert_eq!(grid.counts.keys, fresh.keys, "the kept keys are stale");
    assert_eq!(
        grid.counts.starts, fresh.starts,
        "the kept counts are stale"
    );
    for at in 0..fresh.keys.len() {
        itemed(grid, at);
    }
    keyed(grid);
}

/// Each block has its own key, and each row is found by its key.
fn keyed<B: Blocks>(grid: &Grid<B>) {
    let mut keys = HashSet::new();
    for key in &grid.counts.keys {
        assert!(keys.insert(key), "two blocks are keyed {key}");
    }
    for row in 0..grid.len() {
        let found = grid.key_at(row).and_then(|key| grid.find(key));
        assert_eq!(found, Some(row), "row {row} is not found by its key");
    }
}

/// Each item of block `at` has its own id, and every item laid is the item it lays now.
fn itemed<B: Blocks>(grid: &Grid<B>, at: usize) {
    let (items, source) = (&grid.counts.items[at], (&grid.blocks, at));
    let mut ids = HashSet::new();
    for n in 0..items.len {
        let id = items.item(source, n).id;
        assert!(ids.insert(id), "two items of block {at} are {id}");
    }
    let laid: std::collections::HashMap<_, _> = items.laid().collect();
    let fresh = |n: usize| -> Vec<_> {
        let rows = match grid.blocks.items(at) {
            Some(_) => grid.blocks.item_rows(at, n),
            None => grid.blocks.itemed(at).swap_remove(n).1,
        };
        rows.into_iter().map(super::Row::owned).collect()
    };
    let every = !grid.blocks.keeps_starts(at);
    let checked = (0..items.len).filter(|n| every || laid.contains_key(n));
    for n in checked {
        let rows = fresh(n);
        if let Some(kept) = laid.get(&n) {
            assert_eq!(
                *kept,
                &rows[..],
                "item {n} of block {at} kept rows its stamp no longer stands for"
            );
        }
        let size = items.start(source, n + 1) - items.start(source, n);
        assert_eq!(
            rows.len(),
            size,
            "item {n} of block {at} sizes itself wrong"
        );
    }
}
