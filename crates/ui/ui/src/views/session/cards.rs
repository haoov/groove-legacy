//! A column of folding cards on the ground, scrolled on its own: the Overview's and the MR's.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, from_top};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{flat_row, fold, panel_head};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

/// The column inside `area`, each block as tall as `tall` says; only the blocks in view drawn.
pub(crate) fn column(
    ctx: &mut Ctx,
    (ui, area, scroller): (&Ui, Rect, Scroller),
    tall: &[f32],
    mut draw: impl FnMut(&mut Ctx, usize, Rect),
) {
    let column = room(ctx, area);
    let gap = ctx.tokens.lg;
    let whole: f32 = tall.iter().map(|one| one + gap).sum::<f32>() + ctx.app.cushion;
    ctx.hit(area, Target::Overview);
    let mut y = -ui.offset(scroller);
    ctx.clipped(area, |ctx| {
        for (at, h) in tall.iter().enumerate() {
            if y + h > 0.0 && y < area.h {
                draw(ctx, at, band(column, y, *h));
            }
            y += h + gap;
        }
    });
    let far = (whole - column.h).max(0.0);
    ctx.app.hits.scrolls(scroller, far);
}

/// Where the column's cards stand inside `area`.
pub(crate) fn room(ctx: &Ctx, area: Rect) -> Rect {
    area.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm))
}

/// Whether the card under `key` stands open.
pub(crate) fn shown(ui: &Ui, key: &str) -> bool {
    !ui.session.cards.contains(key)
}

/// A card on the ground, a hairline around it; returns its room.
pub(crate) fn carded(ctx: &mut Ctx, rect: Rect) -> Rect {
    let panel = Panel::default().ground(ctx.styles.ground());
    panel.border(ctx.styles.panel_edge()).draw(ctx, rect);
    rect
}

/// The card's head band, folding the card under `key`; returns the room inside it.
pub(crate) fn headed(ctx: &mut Ctx, room: &mut Rect, (key, shown): (&str, bool)) -> Rect {
    let top = from_top(room, ctx.tokens.bar, 0.0);
    panel_head(ctx, top, !shown);
    flat_row(ctx, top, Target::CardFold(key.to_string()), false);
    let mut inner = top.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    fold(ctx, &mut inner, shown, Role::Faint);
    inner
}

/// The title a gap under the head, taken from the top of `room`.
pub(crate) fn titled(ctx: &mut Ctx, room: &mut Rect, title: &str) {
    let line = from_top(room, ctx.tokens.row + ctx.tokens.md, 0.0);
    let line = line.pad(Edges {
        top: ctx.tokens.md,
        ..Edges::across(ctx.tokens.md, ctx.tokens.md)
    });
    Label::new(title, ctx.styles.session_title(Role::Text)).draw(ctx, line);
}

/// A sidebar heading over what follows it.
pub(crate) fn heading(ctx: &mut Ctx, room: &mut Rect, word: &str) {
    let line = from_top(room, ctx.tokens.row + ctx.tokens.sm, ctx.tokens.xs);
    let mut line = line.pad(Edges {
        top: ctx.tokens.sm,
        ..Edges::all(0.0)
    });
    groove_ui_kit::widgets::cap(ctx, &mut line, word, Role::Ghost);
}

/// A sidebar field: its name in a narrow column, its value beside it.
pub(crate) fn field(ctx: &mut Ctx, room: &mut Rect, (name, value, role): (&str, &str, Role)) {
    let mut line = from_top(room, ctx.tokens.row, 0.0);
    let mut first = groove_ui_kit::shape::from_left(&mut line, ctx.tokens.aside_near, 0.0);
    groove_ui_kit::widgets::cap(ctx, &mut first, name, Role::Ghost);
    Label::new(value, ctx.styles.body(role)).draw(ctx, line);
}
