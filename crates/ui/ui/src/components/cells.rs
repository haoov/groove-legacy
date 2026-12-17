//! The character grid's cells: one character's width, a span of cells, and keys a click away.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::glass_hoverable;

use crate::ctx::Ctx;
use crate::hit::Target;

/// The blank cells between two keys.
const KEYS_GAP: usize = 2;

/// The cells `text` takes on the grid: two for a wide character.
pub(crate) fn width(text: &str) -> usize {
    unicode_width::UnicodeWidthStr::width(text)
}

/// One character's width on the grid.
pub(crate) fn cell(ctx: &Ctx) -> f32 {
    ctx.cell.width
}

/// `line` past its first `cols` cells.
pub(crate) fn after(ctx: &mut Ctx, line: Rect, cols: usize) -> Rect {
    let left = cols as f32 * cell(ctx);
    line.pad(Edges {
        left: left.min(line.w),
        ..Edges::all(0.0)
    })
}

/// `r run  e edit`: each key in the accent, its word after it, the pair a click.
pub(crate) fn keys(ctx: &mut Ctx, room: Rect, acts: &[(char, &str, Target)]) {
    let mut from = 0;
    for (key, word, target) in acts {
        let wide = width(word) + 2;
        let mut slot = cells(ctx, room, (from, wide));
        from += wide + KEYS_GAP;
        glass_hoverable(ctx, slot, target.clone());
        let key = key.to_string();
        let gap = cell(ctx);
        Label::new(&key, ctx.styles.label(Role::Accent)).left(ctx, &mut slot, gap);
        Label::new(word, ctx.styles.body(Role::Muted)).draw(ctx, slot);
    }
}

/// The `wide` cells of `line` from cell `from`.
pub(crate) fn cells(ctx: &mut Ctx, line: Rect, at: (usize, usize)) -> Rect {
    sized(line, cell(ctx), at)
}

/// The `wide` cells of `line` from cell `from`, each `cell` wide.
pub(crate) fn sized(line: Rect, cell: f32, (from, wide): (usize, usize)) -> Rect {
    let left = (from as f32 * cell).min(line.w);
    let right = (line.w - left - wide as f32 * cell).max(0.0);
    line.pad(Edges {
        left,
        right,
        ..Edges::all(0.0)
    })
}
