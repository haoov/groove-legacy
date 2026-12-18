//! Every grid a test builds is checked as it is built; a kept grid lays a block once a stamp.

use std::cell::Cell;

use crate::base::style::Role;
use crate::grid::{Blocks, Counted, Grid, Row, Span};

/// Blocks of rows: each a key, its rows' word and count, and the size it says it has.
struct Sized<'c> {
    blocks: Vec<(u64, &'static str, usize, Option<usize>)>,
    revision: u64,
    laid: &'c Cell<usize>,
}

impl Blocks for Sized<'_> {
    type Target = &'static str;

    fn count(&self) -> usize {
        self.blocks.len()
    }
    fn lines(&self, at: usize) -> Vec<Row<'_, &'static str>> {
        self.laid.set(self.laid.get() + 1);
        let (_, word, rows, _) = self.blocks[at];
        vec![Row::of(vec![Span::thin(word, Role::Text)]); rows]
    }
    fn size(&self, at: usize) -> Option<usize> {
        self.blocks[at].3
    }
    fn key(&self, at: usize) -> u64 {
        self.blocks[at].0
    }
    fn revision(&self) -> u64 {
        self.revision
    }
}

fn built(blocks: Vec<(u64, &'static str, usize, Option<usize>)>) {
    let laid = Cell::new(0);
    let revision = 0;
    Grid::new(Sized {
        blocks,
        revision,
        laid: &laid,
    });
}

#[test]
fn a_sound_grid_builds() {
    built(vec![
        (7, "a", 2, None),
        (9, "b", 0, Some(0)),
        (3, "c", 1, None),
    ]);
}

#[test]
#[should_panic(expected = "two blocks are keyed")]
fn two_blocks_on_one_key_are_refused() {
    built(vec![(7, "a", 2, None), (7, "b", 1, None)]);
}

#[test]
#[should_panic(expected = "sizes itself wrong")]
fn a_size_its_rows_disagree_with_is_refused() {
    built(vec![(7, "a", 2, Some(3))]);
}

#[test]
#[should_panic(expected = "kept rows its stamp no longer stands for")]
fn rows_kept_past_a_change_their_revision_missed_are_refused() {
    let (counted, laid) = (Counted::default(), Cell::new(0));
    let once = |word| {
        let blocks = vec![(7, word, 1, None)];
        Grid::kept(
            Sized {
                blocks,
                revision: 1,
                laid: &laid,
            },
            &counted,
            40,
        );
    };
    once("a");
    once("b");
}

#[test]
fn a_kept_grid_lays_a_block_once_until_its_revision_moves() {
    let (counted, laid) = (Counted::default(), Cell::new(0));
    let frame = |revision| {
        let blocks = vec![(7, "a", 3, Some(3)), (9, "b", 2, Some(2))];
        let grid = Grid::kept(
            Sized {
                blocks,
                revision,
                laid: &laid,
            },
            &counted,
            40,
        );
        laid.set(0);
        grid.rows(0..1);
        laid.get()
    };
    assert_eq!(frame(1), 1, "only the block in sight is laid");
    assert_eq!(
        frame(1),
        0,
        "nothing is laid again while the revision holds"
    );
    assert_eq!(frame(2), 1, "a moved revision lays it again");
}

#[test]
fn a_wide_character_takes_two_cells_and_is_cut_whole() {
    use crate::grid::{rule::cut_end, width};
    assert_eq!(width("pod 日本"), 8);
    let cut = cut_end("日本語です", 6);
    assert_eq!(cut, "日本…");
    assert!(width(&cut) <= 6);
}
