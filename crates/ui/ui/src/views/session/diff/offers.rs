//! What a gap offers the pointer: its lines, from either end.

use groove_gfx::{Align, Rect};
use groove_types::DiffView;

use super::row::Side;

use groove_controllers::workspace::Way;

use crate::components::Gutters;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::Face;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row as row_text;
use groove_ui_kit::widgets::glass_hoverable;

/// The arrows a gap wears: down where the old line stands, up where the new one does.
pub(super) fn gap_marks(
    ctx: &mut Ctx,
    line: Rect,
    row: usize,
    (gutters, view, side): (Gutters, Face, Side),
) {
    ctx.hit(line, Target::Gap { row, way: Way::All });
    for (at, way) in ways(ctx, line, gutters, view, side) {
        let arrow = match way {
            Way::Up => "↑",
            _ => "↓",
        };
        let style = ctx.styles.body(Role::Ghost);
        let wide = ctx.measure(arrow, &style);
        let slot = at.align((wide, at.h), Align::Center, Align::Start);
        glass_hoverable(ctx, slot, Target::Gap { row, way });
        row_text(ctx, slot, 0.0, arrow, style);
    }
}

/// Where each arrow stands: one a gutter cell in inline, one a side in split.
fn ways(ctx: &mut Ctx, line: Rect, gutters: Gutters, view: Face, side: Side) -> Vec<(Rect, Way)> {
    let first = cell(ctx, line, gutters, 0);
    match (view, side) {
        (Face::Stream(DiffView::Inline), _) => {
            vec![(first, Way::Down), (cell(ctx, line, gutters, 1), Way::Up)]
        }
        (Face::Stream(DiffView::Split), Side::Old) => vec![(first, Way::Down)],
        (Face::Stream(DiffView::Split), Side::New) => vec![(first, Way::Up)],
        _ => {
            let (half, other) = groove_ui_kit::shape::halves(first, 0.0);
            vec![(half, Way::Down), (other, Way::Up)]
        }
    }
}

/// The rect one gutter cell of this row stands in.
fn cell(ctx: &mut Ctx, line: Rect, gutters: Gutters, at: usize) -> Rect {
    crate::components::Block::of(ctx, gutters).cell(ctx, line, at)
}
