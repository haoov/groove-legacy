//! Rows joined under the row above them: one item on several lines, walked and held as one.

use super::{Blocks, Grid};

impl<B: Blocks> Grid<B> {
    fn joined(&self, row: usize) -> bool {
        self.line(row).is_some_and(|(one, _)| one.joined)
    }

    /// How many rows `row` heads: itself and the joined rows under it; none when it is joined.
    pub(crate) fn chain(&self, row: usize) -> usize {
        if self.joined(row) {
            return 0;
        }
        1 + (row + 1..self.len())
            .take_while(|at| self.joined(*at))
            .count()
    }

    /// The row that heads `row`.
    pub(crate) fn chain_head(&self, row: usize) -> usize {
        (0..=row).rev().find(|at| !self.joined(*at)).unwrap_or(0)
    }

    /// Where a walk that reached `row` stops: past its joined rows going `down`, else on their head.
    pub(crate) fn stop(&self, row: usize, down: bool) -> usize {
        if !self.joined(row) {
            return row;
        }
        let past = (row + 1..self.len()).find(|at| !self.joined(*at));
        match past.filter(|_| down) {
            Some(at) => at,
            None => self.chain_head(row),
        }
    }
}
