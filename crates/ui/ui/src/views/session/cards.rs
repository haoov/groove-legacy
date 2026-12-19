//! Where a column stands in the middle, and which sections stand open.

use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;

/// Where the column's cards stand inside `area`.
pub(crate) fn room(ctx: &Ctx, area: Rect) -> Rect {
    area.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm))
}

/// Whether the card under `key` stands open.
pub(crate) fn shown(ui: &Ui, key: &str) -> bool {
    !ui.session.cards.contains(key)
}
