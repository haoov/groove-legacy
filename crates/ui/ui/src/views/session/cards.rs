//! Where a column stands in the middle, which sections stand open, and the sidebar's fields.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::text::Label;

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
