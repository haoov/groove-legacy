//! A rect cut into a grid of equal columns and fixed rows, scrolled, as a dashboard lays cards.

use groove_gfx::Rect;

/// The grid over `area`: `columns` across, rows `row` tall, `gap` between cards, scrolled by `offset`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cells {
    pub area: Rect,
    pub columns: u8,
    pub row: f32,
    pub gap: f32,
    pub offset: f32,
}

impl Cells {
    fn column(&self) -> f32 {
        (self.area.w + self.gap) / f32::from(self.columns)
    }

    /// The card that spans `w` columns and `h` rows from column `x`, row `y`.
    pub fn rect(&self, (x, y): (u8, u16), (w, h): (u8, u8)) -> Rect {
        let column = self.column();
        Rect::new(
            self.area.x + f32::from(x) * column,
            self.area.y - self.offset + f32::from(y) * self.row,
            f32::from(w) * column - self.gap,
            f32::from(h) * self.row - self.gap,
        )
    }

    /// The column and row nearest the point, which may stand outside the grid.
    pub fn nearest(&self, (x, y): (f32, f32)) -> (i32, i32) {
        let across = (x - self.area.x) / self.column();
        let down = (y - self.area.y + self.offset) / self.row;
        (across.round() as i32, down.round() as i32)
    }

    /// How many columns and rows span `(width, height)` pixels, the gap included.
    pub fn spans(&self, (width, height): (f32, f32)) -> (i32, i32) {
        let across = (width + self.gap) / self.column();
        let down = (height + self.gap) / self.row;
        (across.round() as i32, down.round() as i32)
    }
}
