//! The grid's column in sight: which rows show at a scroll, and the scroll that shows a row.

/// The column in sight: how many rows, one row's height, the room's height.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sight {
    pub rows: usize,
    pub line: f32,
    pub room: f32,
    /// Whether a column shorter than the room rests on its foot, not its top.
    pub foot: bool,
}

impl Sight {
    fn total(self) -> f32 {
        self.rows as f32 * self.line
    }

    pub(crate) fn extent(self) -> f32 {
        (self.total() - self.room).max(0.0)
    }

    /// The scroll from the column's foot that stands `top` pixels down from its top.
    pub(crate) fn ended(self, top: f32) -> f32 {
        (self.extent() - top).clamp(0.0, self.extent())
    }

    /// Where `row`'s top stands under the room's top at `scroll`.
    pub(crate) fn y(self, row: usize, scroll: f32) -> f32 {
        let first = match self.foot {
            true => self.room - self.total(),
            false => -self.extent(),
        };
        first + scroll + row as f32 * self.line
    }

    /// The scroll that stands `row` at the room's top, or as near as the column lets it.
    pub(crate) fn topped(self, row: usize) -> f32 {
        let scroll = self.total() - self.room - row as f32 * self.line;
        scroll.clamp(0.0, self.extent())
    }

    /// The scroll nearest `scroll` that shows `row` whole.
    pub(crate) fn showing(self, row: usize, scroll: f32) -> f32 {
        let y = self.y(row, scroll);
        let scroll = match y {
            y if y < 0.0 => scroll - y,
            y if y + self.line > self.room => scroll - (y + self.line - self.room),
            _ => scroll,
        };
        scroll.clamp(0.0, self.extent())
    }

    /// The rows at least partly in sight at `scroll`.
    pub(crate) fn seen(self, scroll: f32) -> std::ops::Range<usize> {
        let first = (-self.y(0, scroll) / self.line).floor().max(0.0) as usize;
        let last = ((self.room - self.y(0, scroll)) / self.line)
            .ceil()
            .max(0.0) as usize;
        first.min(self.rows)..last.min(self.rows)
    }
}
