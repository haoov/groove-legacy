//! What a pane paints over its rows each frame, from its state: the asked tint, where a drop lands.

use crate::base::ground::Ground as Solid;
use crate::base::style::Role;
use crate::shape::{Panel, band, ground};
use crate::widgets::{caret_bar, glass_chosen, glass_lit, text_band};
use groove_gfx::Rect;

use super::cells::sized;
use super::row::{Row, RowKey};
use super::search::cells_of;
use crate::base::ctx::{App, Ctx};
use crate::text::row as text_row;

/// The rows a pane marks, each by what it stands for.
#[derive(Debug, Clone, PartialEq)]
pub struct Marks<T> {
    /// The row a question stands on, tinted.
    pub asked: Option<T>,
    /// The row a carried row lands over, or under when `true`.
    pub drop: Option<(T, bool)>,
    /// The row lit as where a carried row goes.
    pub lit: Option<T>,
    /// The rows on the chosen ground: what the middle shows.
    pub chosen: Vec<T>,
    /// The rows faded, left behind by the row carried.
    pub ghost: Option<T>,
    pub cells: Cells,
    /// What a search found, each on its row's key, the one it stands on `true`.
    pub found: Vec<(RowKey, (usize, usize), bool)>,
}

impl<T> Default for Marks<T> {
    fn default() -> Self {
        Self {
            asked: None,
            drop: None,
            lit: None,
            chosen: Vec::new(),
            ghost: None,
            cells: Cells::default(),
            found: Vec::new(),
        }
    }
}

/// A caret, solid while typed into, NORMAL's block, and the selected columns, each on its row's key.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Cells {
    pub cursor: Option<(RowKey, usize, bool)>,
    pub block: Option<(RowKey, usize)>,
    pub selected: Vec<(RowKey, (usize, usize))>,
}

/// Whether `row` stands for `target`: a click on it, or one of its keys.
fn stands<T: PartialEq>(row: &Row<T>, target: &T) -> bool {
    row.target.as_ref() == Some(target) || row.acts.iter().any(|(_, one)| one == target)
}

/// The tint under the row asked about.
pub fn under<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    (row, marks): (&Row<A::Target>, &Marks<A::Target>),
) {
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

pub fn ghosted<T: PartialEq>(row: &Row<T>, marks: &Marks<T>) -> bool {
    marks.ghost.as_ref().is_some_and(|one| stands(row, one))
}

/// The rule over or under the row a carried row would land by.
pub fn over<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    (row, marks): (&Row<A::Target>, &Marks<A::Target>),
) {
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
pub fn found<T>(ctx: &mut Ctx<'_, impl App>, line: Rect, key: Option<RowKey>, marks: &Marks<T>) {
    let Some(key) = key else {
        return;
    };
    let cell = ctx.cell.width;
    let x = |(from, to): (usize, usize)| (from as f32 * cell, to as f32 * cell);
    if let Some((_, cols)) = marks.cells.selected.iter().find(|(at, _)| *at == key) {
        let color = ctx.styles.selection();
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

/// The caret's bar over row `key`'s text, or the block over the letter it stands on.
pub fn caret<T: Clone>(
    ctx: &mut Ctx<'_, impl App>,
    line: Rect,
    (key, row): (Option<RowKey>, &Row<T>),
    marks: &Marks<T>,
) {
    let on = |at: &RowKey| Some(*at) == key;
    if let Some((_, col, _)) = marks.cells.cursor.filter(|(at, ..)| on(at)) {
        let color = ctx.styles.caret();
        let x = sized(line, ctx.cell.width, (col, 0)).x;
        caret_bar(ctx, x, line, color);
    }
    if let Some((_, col)) = marks.cells.block.filter(|(at, _)| on(at)) {
        block(ctx, line, row, col);
    }
}

/// NORMAL's block on cell `col`: the caret's colour, its letter dark on it.
pub fn block<T: Clone>(ctx: &mut Ctx<'_, impl App>, line: Rect, row: &Row<T>, col: usize) {
    let cell = ctx.cell.width;
    let cells = cells_of(row, ((line.w / cell).floor() as usize, ctx.now));
    let letter = cells.get(col).copied().filter(|one| *one != '\0');
    let wide = 1 + usize::from(cells.get(col + 1) == Some(&'\0'));
    let at = sized(line, cell, (col, wide));
    let color = ctx.styles.caret();
    ctx.quad(at, color);
    let mut style = ctx.styles.thin(Role::Text);
    style.color = ctx.styles.deep();
    text_row(ctx, at, 0.0, &letter.unwrap_or(' ').to_string(), style);
}
