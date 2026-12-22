//! The grid's column in sight: which rows show at a scroll, and the scroll that shows a row.

/// The column in sight: how many rows, one row's height, the room's height.
#[derive(Debug, Clone, Copy)]
pub struct Sight {
    pub rows: usize,
    pub line: f32,
    pub room: f32,
    /// Whether a column shorter than the room rests on its foot, not its top.
    pub foot: bool,
    /// The first rows, which stand at the top whatever the scroll.
    pub pinned: usize,
}

impl Sight {
    /// The height the pinned rows take.
    pub fn head(self) -> f32 {
        self.pinned.min(self.rows) as f32 * self.line
    }

    /// The room the scrolled rows have, under the pinned ones.
    fn under(self) -> f32 {
        (self.room - self.head()).max(0.0)
    }

    fn total(self) -> f32 {
        self.rows.saturating_sub(self.pinned) as f32 * self.line
    }

    pub fn extent(self) -> f32 {
        (self.total() - self.under()).max(0.0)
    }

    /// The scroll from the column's foot that stands `top` pixels down from its top.
    pub fn ended(self, top: f32) -> f32 {
        (self.extent() - top).clamp(0.0, self.extent())
    }

    /// Where `row`'s top stands under the room's top at `scroll`.
    pub fn y(self, row: usize, scroll: f32) -> f32 {
        if row < self.pinned {
            return row as f32 * self.line;
        }
        let first = match self.foot {
            true => self.under() - self.total(),
            false => -self.extent(),
        };
        self.head() + first + scroll + (row - self.pinned) as f32 * self.line
    }

    /// The scroll that stands `row` at the room's top, or as near as the column lets it.
    pub fn topped(self, row: usize) -> f32 {
        let row = row.saturating_sub(self.pinned) as f32;
        let scroll = self.total() - self.under() - row * self.line;
        scroll.clamp(0.0, self.extent())
    }

    /// The scroll nearest `scroll` that shows `row` whole.
    pub fn showing(self, row: usize, scroll: f32) -> f32 {
        if row < self.pinned {
            return scroll;
        }
        let y = self.y(row, scroll) - self.head();
        let scroll = match y {
            y if y < 0.0 => scroll - y,
            y if y + self.line > self.under() => scroll - (y + self.line - self.under()),
            _ => scroll,
        };
        scroll.clamp(0.0, self.extent())
    }

    /// The scroll that puts `row` at `part` of the room: 0 its top, 1 its foot.
    pub fn placed(self, row: usize, scroll: f32, part: f32) -> f32 {
        let y = self.y(row.max(self.pinned), scroll) - self.head();
        let scroll = scroll - y + part * (self.under() - self.line);
        scroll.clamp(0.0, self.extent())
    }

    /// The scrolled rows at least partly in sight at `scroll`, the pinned ones left out.
    pub fn seen(self, scroll: f32) -> std::ops::Range<usize> {
        let top = self.y(self.pinned, scroll) - self.head();
        let first = (-top / self.line).floor().max(0.0) as usize + self.pinned;
        let last = ((self.under() - top) / self.line).ceil().max(0.0) as usize + self.pinned;
        first.min(self.rows)..last.min(self.rows)
    }
}
