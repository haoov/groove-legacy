//! A search of a code view's rows: `/`'s query row at their foot, a search's bar over them.

use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::paint::paint;
use crate::grid::slash::foot;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::Panel;
use groove_ui_kit::text::row;
use groove_ui_kit::widgets::Search;

/// The query row at the foot of `column` while the find is open.
pub(crate) fn below(ctx: &mut Ctx, column: &mut Rect, ui: &Ui) {
    let Some(find) = ui.session.find.as_ref() else {
        return;
    };
    let tall = Spec::default().height(ctx.cell.height);
    let [rest, line] = column_in(*column, [Spec::fill(), tall]);
    *column = rest;
    let said = match (find.query.is_empty(), find.hits.len(), find.typing) {
        (true, ..) | (false, 1.., true) => None,
        (false, 0, _) => Some(("none".to_string(), Role::Bad)),
        (false, all, false) => Some((format!("{}/{all}", find.at + 1), Role::Faint)),
    };
    let mut typed = foot(&find.query, find.typing, said);
    typed.target = Some(Target::Finding);
    paint(ctx, line, &typed);
}

/// A search's own row from the top of `column`, a hairline around it, its count at its end.
pub(crate) fn row_over(
    ctx: &mut Ctx,
    column: &mut Rect,
    search: Search<'_, Target>,
    counted: Option<&str>,
) -> Rect {
    let (bar, sm) = (ctx.tokens.bar, ctx.tokens.sm);
    let [bar, _, rest] = column_in(*column, [Spec::tall(bar), Spec::tall(sm), Spec::fill()]);
    *column = rest;
    Panel::default()
        .border(ctx.styles.panel_edge())
        .draw(ctx, bar);
    let field = bar.pad(Edges::across(ctx.tokens.md, ctx.tokens.sm));
    search.code().faint(Role::Faint).draw(ctx, field);
    if let Some(text) = counted {
        count(ctx, field, text);
    }
    field
}

/// How many matches there are, at the bar's own end.
pub(crate) fn count(ctx: &mut Ctx, bar: Rect, text: &str) {
    let style = ctx.styles.code(Role::Faint);
    let width = ctx.measure(text, &style);
    let wide = |width: f32| Spec::default().width(width);
    let [_, at, _] = row_in(bar, [Spec::fill(), wide(width), wide(ctx.tokens.md)]);
    row(ctx, at, 0.0, text, style);
}
