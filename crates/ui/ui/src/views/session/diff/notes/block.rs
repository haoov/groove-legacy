//! One shown note's block on the rows of its file.

use groove_controllers::AppState;
use groove_types::Note;

use super::{Block, Slot, UNDER, anchored, starts};
use crate::views::session::Face;
use crate::views::session::diff::wrap::{Compacted, wrapped};

/// One note's block, on the rows of the file it is about; a hidden one takes none.
pub(super) fn block(
    app: &AppState,
    (view, lines): (Face, Option<&[usize]>),
    (note, at, hidden): (&Note, usize, bool),
    (cols, compacted): (usize, &Compacted),
) -> Option<Block> {
    let anchor = note.anchor.as_ref()?;
    let after = anchored(app, (view, lines), anchor)?;
    let said = if hidden {
        Vec::new()
    } else {
        wrapped(note, cols, compacted)
    };
    let rows = match hidden {
        true => 0,
        false => said.len().max(1) + 1 + UNDER,
    };
    Some(Block {
        after,
        from: anchored(app, (view, lines), &starts(anchor)).unwrap_or(after),
        rows,
        at,
        acts: !hidden,
        typing: 0,
        said,
    })
}

impl super::Inline {
    /// The piece of the reply being typed that row `row` of its field shows.
    pub(crate) fn piece(&self, row: usize) -> Option<(usize, usize, usize)> {
        self.typed.get(row).copied()
    }

    /// How many rows the reply being typed takes.
    pub(crate) fn typed_rows(&self) -> usize {
        self.typed.len()
    }
}

impl Block {
    /// What one row of the block holds, counted from its first.
    pub(super) fn slot(&self, row: usize) -> Slot {
        if row + UNDER >= self.rows {
            return Slot::Pad;
        }
        let at = self.at;
        let said = self.said.len().max(1);
        match row.checked_sub(said) {
            None => Slot::Note { at, row },
            Some(row) if row < self.typing => Slot::Typed { row },
            Some(_) if self.typing > 0 => Slot::Footer,
            Some(_) => Slot::Acts { at },
        }
    }
}
