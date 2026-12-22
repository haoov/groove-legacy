//! What stands left of a line of code: the number cells, its marks' and folds' columns.

use groove_gfx::{Edges, Rect};

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;

/// The gutter a surface asks for: how many number columns, and their longest number.
#[derive(Debug, Clone, Copy)]
pub struct Gutters {
    pub cells: usize,
    pub digits: usize,
    /// A column before the numbers for the marks a line carries.
    pub marks: bool,
    /// A column after the numbers for the caret that folds a block.
    pub folds: bool,
}

/// The gutter block, measured once for the surface.
#[derive(Debug, Clone, Copy)]
pub struct Block {
    cells: usize,
    pub width: f32,
    /// The marks' column, before the numbers; none when the surface has no marks.
    pub mark: f32,
    /// The folds' column, after the numbers; none when the surface folds nothing.
    pub fold: f32,
}

impl Block {
    pub fn of<A: App>(ctx: &mut Ctx<'_, A>, gutters: Gutters) -> Self {
        let numbers = ctx.styles.code(Role::Ghost);
        let widest = "0".repeat(gutters.digits);
        Self {
            cells: gutters.cells,
            width: ctx.measure(&widest, &numbers),
            mark: match gutters.marks {
                true => ctx.tokens.icon + ctx.tokens.xs,
                false => 0.0,
            },
            fold: match gutters.folds {
                true => ctx.tokens.small + ctx.tokens.sm,
                false => 0.0,
            },
        }
    }

    /// The rect number cell `at` of a row in `line` stands in.
    pub fn cell<A: App>(&self, ctx: &Ctx<'_, A>, line: Rect, at: usize) -> Rect {
        let small = ctx.tokens.sm;
        let x = line.x + small + self.mark + at as f32 * (self.width + small);
        Rect::new(x, line.y, self.width, line.h)
    }

    /// Where the last number cell ends, which every number is right-aligned to.
    pub fn numbers_end<A: App>(&self, ctx: &Ctx<'_, A>, rect: Rect) -> f32 {
        if self.cells == 0 {
            return rect.x;
        }
        let small = ctx.tokens.sm;
        let before = (self.width + small) * (self.cells - 1) as f32;
        rect.x + small + self.mark + before + self.width
    }

    /// Where a line's marks stand, before its numbers.
    pub fn marked<A: App>(&self, ctx: &Ctx<'_, A>, line: Rect) -> Rect {
        Rect::new(line.x + ctx.tokens.sm, line.y, self.mark, line.h)
    }

    /// Where a line's text starts, past every gutter and the hairline.
    pub fn content<A: App>(&self, ctx: &Ctx<'_, A>, rect: Rect) -> f32 {
        if self.cells == 0 {
            return rect.x;
        }
        let small = ctx.tokens.sm;
        let block = (self.width + small) * self.cells as f32;
        rect.x + small + self.mark + block + self.fold + ctx.tokens.md
    }

    /// Where a line's fold caret stands, between its numbers and the rule.
    pub fn folding<A: App>(&self, ctx: &Ctx<'_, A>, line: Rect) -> Rect {
        let x = self.numbers_end(ctx, line) + ctx.tokens.sm;
        Rect::new(x, line.y, ctx.tokens.small, line.h)
    }
}

/// Where a line's text stands, scrolled `across` to the left, and the room it is clipped to.
pub fn rooms<A: App>(ctx: &Ctx<'_, A>, line: Rect, gutter: Block, across: f32) -> (Rect, Rect) {
    let at = gutter.content(ctx, line);
    let room = line.pad(Edges::across(at - line.x, 0.0));
    let rect = Rect {
        x: room.x - across,
        w: room.w + across,
        ..room
    };
    (rect, room)
}
