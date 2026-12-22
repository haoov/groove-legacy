//! A fold: its body built only while open, its head found from any row of it.

use crate::base::style::Role;
use crate::grid::{Blocks, Fold, Folding, Grid, Look, Row, Sight, Span};

const STEPS: &str = "steps";

fn fold(open: bool) -> Fold<'static, &'static str> {
    let said = vec![Span::named("STEPS", Role::Text)];
    Fold::new(Look::Rule(Role::Ghost), said, (STEPS, open))
}

#[test]
fn a_closed_fold_never_builds_its_body() {
    let rows = fold(false).rows(40, || panic!("the body of a closed fold was built"));
    assert_eq!(rows.len(), 1, "the head alone");
    let rows = fold(true).rows(40, || vec![Row::blank(), Row::blank()]);
    assert_eq!(rows.len(), 3, "the head and its body");
}

/// Blocks of rows laid out once.
struct Laid(Vec<Vec<Row<'static, &'static str>>>);

impl Blocks for Laid {
    type Target = &'static str;

    fn count(&self) -> usize {
        self.0.len()
    }
    fn lines(&self, at: usize) -> Vec<Row<'_, &'static str>> {
        self.0[at].clone()
    }
    fn key(&self, at: usize) -> u64 {
        at as u64 + 10
    }
    fn revision(&self) -> u64 {
        0
    }
}

#[test]
fn a_body_row_in_a_later_block_finds_its_head() {
    let head = fold(true).rows(40, || vec![Row::blank()]);
    let mut later = Row::blank();
    later.fold = Some(Folding {
        target: STEPS,
        head: false,
        open: true,
    });
    let blocks = Laid(vec![vec![Row::blank()], head, vec![Row::blank(), later]]);
    let grid = Grid::new(blocks);
    let target = STEPS;
    assert_eq!(
        grid.head_of(4, &target),
        Some(1),
        "back over the block between"
    );
    assert_eq!(grid.head_of(0, &target), None, "nothing over its head");
}

/// A fold of ten body rows, then five plain rows, in a sight four rows tall.
fn long() -> (Grid<Laid>, Sight) {
    let head = fold(true).rows(40, || vec![Row::blank(); 10]);
    let grid = Grid::new(Laid(vec![head, vec![Row::blank(); 5]]));
    let sight = Sight {
        rows: grid.len(),
        line: 10.0,
        room: 40.0,
        foot: false,
        pinned: 0,
    };
    (grid, sight)
}

#[test]
fn a_head_sticks_while_its_body_scrolls_under_it_and_leaves_at_its_end() {
    let (grid, sight) = long();
    let stuck = |top| grid.stuck(sight, sight.topped(top));
    assert_eq!(stuck(0), None, "the head in its place");
    assert_eq!(stuck(3), Some(0), "the body under it");
    assert_eq!(stuck(10), Some(0), "its last row at the top");
    assert_eq!(stuck(11), None, "past its body");
}

#[test]
fn a_row_walked_to_under_a_stuck_head_is_scrolled_out_from_under_it() {
    let (grid, sight) = long();
    let scroll = grid.clear(sight, (4, sight.topped(4)));
    assert!(sight.y(4, scroll) >= sight.line, "a row under the head");
    assert_eq!(grid.clear(sight, (0, sight.topped(0))), sight.topped(0));
}
