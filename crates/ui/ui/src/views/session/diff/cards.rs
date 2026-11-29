//! Read notes' cards: one card each in the forge's tint over the rows it takes, its words on it.

use groove_gfx::Rect;

use super::notes::{Slot, floats};
use super::row::Side;
use crate::components::{Block, Gutters, Line, Room, Rows, card_across, code};
use crate::ctx::Ctx;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::Panel;

/// The rows drawn, then the read notes' cards over them on the new side.
pub(super) fn painted(
    ctx: &mut Ctx,
    rect: Rect,
    (lines, first, gutters, across): (&[Line<'_>], usize, Gutters, f32),
    (side, slots, drafted): (Side, &[Slot], &[bool]),
    scroll: f32,
) -> Vec<Rect> {
    let shown = |floating| Rows {
        lines,
        first,
        gutters,
        across,
        floating,
    };
    let drawn = code(ctx, rect, shown(false), scroll);
    if side != Side::Old {
        draw(ctx, rect, shown(true), (slots, &drawn, drafted), scroll);
    }
    drawn
}

/// The cards of the read notes in the window, on a layer over the rows, then their words.
pub(super) fn draw(
    ctx: &mut Ctx,
    rect: Rect,
    rows: Rows<'_>,
    (slots, drawn, drafted): (&[Slot], &[Rect], &[bool]),
    scroll: f32,
) {
    if !slots.iter().any(floats) {
        return;
    }
    let block = Block::of(ctx, rows.gutters);
    ctx.layer();
    ctx.clipped(rect, |ctx| {
        for (from, to) in runs(slots) {
            let draft = slots[from..=to].iter().any(|one| match one {
                Slot::Note { at, .. } | Slot::Acts { at } => drafted.get(*at) == Some(&true),
                _ => false,
            });
            pane(
                ctx,
                (drawn[from], drawn[to]),
                (slots[from], slots[to]),
                (block, draft),
            );
        }
    });
    code(ctx, rect, rows, scroll);
}

/// One card from its first row to its last: half a row inside where it opens or closes, run
/// past the window where the window cuts it.
fn pane(
    ctx: &mut Ctx,
    (first, last): (Rect, Rect),
    (opens, closes): (Slot, Slot),
    (block, draft): (Block, bool),
) {
    let across = card_across(ctx, first, block);
    let line = ctx.tokens.code_line;
    let top = match opens {
        Slot::Pad {
            room: Room::Over, ..
        } => first.h / 2.0,
        _ => -line,
    };
    let bottom = match closes {
        Slot::Pad {
            room: Room::Under, ..
        } => last.y + last.h / 2.0,
        _ => last.bottom() + line,
    };
    let card = groove_ui_kit::shape::band(across, top, bottom - first.y - top);
    let role = if draft { Role::Accent } else { Role::Attention };
    Panel::default()
        .ground(ctx.styles.row_tint(role))
        .border(ctx.styles.band_edge(role))
        .draw(ctx, card);
}

/// Each card's first and last row in the window, a card ending at the room under it.
fn runs(slots: &[Slot]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    let mut open = false;
    for (at, slot) in slots.iter().enumerate() {
        if !floats(slot) {
            open = false;
            continue;
        }
        match (open, out.last_mut()) {
            (true, Some(last)) => last.1 = at,
            _ => out.push((at, at)),
        }
        open = !matches!(
            slot,
            Slot::Pad {
                room: Room::Under,
                ..
            }
        );
    }
    out
}
