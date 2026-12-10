//! A column of folding cards on the ground, scrolled on its own: the Overview's and the MR's.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::band;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Origin, Pane, flat_row, fold};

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

/// A card in `origin`'s colours folding under `key`: the room inside its head, then its room.
pub(crate) fn card(
    ctx: &mut Ctx,
    rect: Rect,
    origin: Origin,
    (key, shown): (&str, bool),
) -> (Rect, Rect) {
    let paned = Pane::new().origin(origin).headed(shown).draw(ctx, rect);
    let top = paned.head.unwrap_or_default();
    flat_row(ctx, top, Target::CardFold(key.to_string()), false);
    let mut inner = top.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    fold(ctx, &mut inner, shown, Role::Faint);
    (inner, paned.room)
}

/// The title a gap under the head, taken from the top of `room`.
pub(crate) fn titled(ctx: &mut Ctx, room: &mut Rect, title: &str) {
    let [line, rest] = column_in(
        *room,
        [Spec::tall(ctx.tokens.row + ctx.tokens.md), Spec::fill()],
    );
    *room = rest;
    let line = line.pad(Edges {
        top: ctx.tokens.md,
        ..Edges::across(ctx.tokens.md, ctx.tokens.md)
    });
    Label::new(title, ctx.styles.session_title(Role::Text)).draw(ctx, line);
}

/// A sidebar heading over what follows it.
pub(crate) fn heading(ctx: &mut Ctx, room: &mut Rect, word: &str) {
    let [line, _, rest] = column_in(
        *room,
        [
            Spec::tall(ctx.tokens.row + ctx.tokens.sm),
            Spec::tall(ctx.tokens.xs),
            Spec::fill(),
        ],
    );
    *room = rest;
    let mut line = line.pad(Edges {
        top: ctx.tokens.sm,
        ..Edges::all(0.0)
    });
    groove_ui_kit::widgets::cap(ctx, &mut line, word, Role::Ghost);
}

/// A sidebar field: its name in a narrow column, its value beside it.
pub(crate) fn field(ctx: &mut Ctx, room: &mut Rect, (name, value, role): (&str, &str, Role)) {
    let [mut line, rest] = column_in(*room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *room = rest;
    let [mut first, rest] = row_in(line, [Spec::wide(ctx.tokens.aside_near), Spec::fill()]);
    line = rest;
    groove_ui_kit::widgets::cap(ctx, &mut first, name, Role::Ghost);
    Label::new(value, ctx.styles.body(role)).draw(ctx, line);
}
