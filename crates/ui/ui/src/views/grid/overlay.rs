//! What a pane paints over its rows each frame, from its state: the asked tint, where a drop lands.

use groove_gfx::Rect;
use groove_ui_kit::base::ground::Ground as Solid;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, ground};
use groove_ui_kit::widgets::{caret_bar, glass_chosen, glass_lit, text_band};

use super::row::{Row, RowKey};
use crate::components::cells::sized;
use crate::ctx::Ctx;
use crate::hit::Target;

/// The rows a pane marks, each by what it stands for.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Marks {
    /// The row a question stands on, tinted.
    pub asked: Option<Target>,
    /// The row a carried row lands over, or under when `true`.
    pub drop: Option<(Target, bool)>,
    /// The row lit as where a carried row goes.
    pub lit: Option<Target>,
    /// The rows on the chosen ground: what the middle shows.
    pub chosen: Vec<Target>,
    /// The rows faded, left behind by the row carried.
    pub ghost: Option<Target>,
    pub cells: Cells,
    /// What a search found, each on its row's key, the one it stands on `true`.
    pub found: Vec<(RowKey, (usize, usize), bool)>,
}

/// A terminal's cursor, solid while typed into, and its selected columns, each on its row's key.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Cells {
    pub cursor: Option<(RowKey, usize, bool)>,
    pub selected: Vec<(RowKey, (usize, usize))>,
}

/// Whether `row` stands for `target`: a click on it, or one of its keys.
fn stands(row: &Row, target: &Target) -> bool {
    row.target.as_ref() == Some(target) || row.acts.iter().any(|(_, one)| one == target)
}

/// The tint under the row asked about.
pub(crate) fn under(ctx: &mut Ctx, line: Rect, (row, marks): (&Row, &Marks)) {
    if marks.asked.as_ref().is_some_and(|one| stands(row, one)) {
        let tint = ctx.styles.band_tint(Role::Accent);
        Panel::default().ground(tint).draw(ctx, line);
    }
    if marks.lit.as_ref().is_some_and(|one| stands(row, one)) {
        glass_lit(ctx, line);
    }
    if marks.chosen.iter().any(|one| stands(row, one)) {
        glass_chosen(ctx, line);
    }
}

pub(crate) fn ghosted(row: &Row, marks: &Marks) -> bool {
    marks.ghost.as_ref().is_some_and(|one| stands(row, one))
}

/// The rule over or under the row a carried row would land by.
pub(crate) fn over(ctx: &mut Ctx, line: Rect, (row, marks): (&Row, &Marks)) {
    let Some((target, below)) = &marks.drop else {
        return;
    };
    if !stands(row, target) {
        return;
    }
    let thick = ctx.tokens.hairline * 2.0;
    let y = if *below { line.h } else { 0.0 };
    ground(
        ctx,
        band(line, y - thick / 2.0, thick),
        Solid::Solid(Role::Working),
    );
}

/// The selection and the search's hits under row `key`'s text.
pub(crate) fn found(ctx: &mut Ctx, line: Rect, key: Option<RowKey>, marks: &Marks) {
    let Some(key) = key else {
        return;
    };
    let cell = ctx.cell.width;
    let x = |(from, to): (usize, usize)| (from as f32 * cell, to as f32 * cell);
    if let Some((_, cols)) = marks.cells.selected.iter().find(|(at, _)| *at == key) {
        let color = ctx.styles.held();
        text_band(ctx, line, x(*cols), color);
    }
    for (_, cols, standing) in marks.found.iter().filter(|(at, ..)| *at == key) {
        let color = match standing {
            true => ctx.styles.standing(),
            false => ctx.styles.found(),
        };
        text_band(ctx, line, x(*cols), color);
    }
}

/// The caret's bar over row `key`'s text, where it stands on it.
pub(crate) fn caret(ctx: &mut Ctx, line: Rect, key: Option<RowKey>, marks: &Marks) {
    let Some((_, col, _)) = marks.cells.cursor.filter(|(at, ..)| Some(*at) == key) else {
        return;
    };
    let color = ctx.styles.caret();
    let x = sized(line, ctx.cell.width, (col, 0)).x;
    caret_bar(ctx, x, line, color);
}
