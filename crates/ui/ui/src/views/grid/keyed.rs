//! A row by its key, and the key of a row: block, item, row in the item.

use super::{Blocks, Grid, RowKey};

impl<B: Blocks> Grid<B> {
    /// The row `key` names, or its item's last when the item grew shorter, its block's first when it went.
    pub(crate) fn find(&self, (block, item, row): RowKey) -> Option<usize> {
        let at = self.counts.find(block)?;
        let inside = if let Some(items) = self.counts.items(at) {
            items.find(item).map_or(0, |no| {
                items.starts[no] + row.min(items.size(no).saturating_sub(1))
            })
        } else if self.counts.lined(at).is_some() {
            self.blocks
                .line_row(at, item)
                .map_or(0, |first| first + row)
        } else {
            row
        };
        self.row_of((at, inside))
    }

    /// The key of row `row`: its block's, its item's, and its row in the item.
    pub(crate) fn key_at(&self, row: usize) -> Option<RowKey> {
        let (at, inside) = self.held(row)?;
        let block = *self.counts.keys.get(at)?;
        if let Some(items) = self.counts.items(at) {
            let (no, row) = items.at(inside);
            return Some((block, items.id(no), row));
        }
        if self.counts.lined(at).is_some() {
            let (id, part) = self.blocks.line_at(at, inside);
            return Some((block, id, part));
        }
        Some((block, 0, inside))
    }
}
