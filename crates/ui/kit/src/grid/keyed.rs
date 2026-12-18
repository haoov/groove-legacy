//! A row by its key, and the key of a row: block, item, row in the item.

use super::{Blocks, Grid, RowKey};

impl<B: Blocks> Grid<B> {
    /// The row `key` names, or its item's last when the item grew shorter, its block's first when it went.
    pub fn find(&self, (block, item, row): RowKey) -> Option<usize> {
        let at = self.counts.find(block)?;
        let (items, source) = (&self.counts.items[at], (&self.blocks, at));
        let inside = items.find(source, item).map_or(0, |n| {
            let (start, end) = (items.start(source, n), items.start(source, n + 1));
            start + row.min(end.saturating_sub(start + 1))
        });
        self.row_of((at, inside))
    }

    /// The key of row `row`: its block's, its item's, and its row in the item.
    pub fn key_at(&self, row: usize) -> Option<RowKey> {
        let (at, inside) = self.held(row)?;
        let block = *self.counts.keys.get(at)?;
        let (items, source) = (&self.counts.items[at], (&self.blocks, at));
        let (n, row) = items.at(source, inside);
        Some((block, items.item(source, n).id, row))
    }
}
