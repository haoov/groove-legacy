//! The marks over the code's grid text, each on whole cells: ground, gutter, bands, caret, faults, blame.

use groove_gfx::Rect;
use groove_types::{Capture, RowKind};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, ruled, strip};
use groove_ui_kit::text::row as text_row;
use groove_ui_kit::widgets::{Badge, caret, caret_bar, text_band, wavy};

use groove_controllers::AppState;

use crate::components::Block;
use crate::components::cells::{sized, width};
use crate::ctx::Ctx;
use crate::grid::{Row, overlay};
use crate::hit::Target;
use crate::views::session::diff::row::Marks;
use crate::{KeyMode, Region, Ui};

/// One row's marks, its number when it starts a line, its text's cells, and who last changed it.
pub(super) struct Marked<'a> {
    /// A number a gutter cell, on a line's first row only.
    pub(super) numbers: &'a [String],
    pub(super) marks: &'a Marks,
    pub(super) cells: usize,
    pub(super) blame: Option<(&'a str, Option<&'a str>)>,
    pub(super) kind: RowKind,
    /// A side of a split row with no line on it.
    pub(super) empty: bool,
}

/// Where a row stands: the whole line, its text scrolled across, and the room the text is cut to.
pub(super) type Placed = (Rect, Rect, Rect);

/// The row's ground and gutter, then the bands under its text; a blank side hatched, a gap ruled.
pub(super) fn under(ctx: &mut Ctx, (line, text, room): Placed, row: &Marked, block: Block) {
    if row.empty {
        let (color, gap) = (ctx.styles.hatch(), ctx.tokens.hatch);
        return ctx.hatched(line, color, gap);
    }
    if let RowKind::Gap(_) = row.kind {
        return ruled(ctx, line, ctx.styles.line());
    }
    if let Some(color) = ctx.styles.row_ground(row.kind) {
        Panel::default().ground(color).draw(ctx, line);
    }
    if row.marks.caret.is_some() {
        Panel::default()
            .ground(ctx.styles.here_ground())
            .draw(ctx, line);
    }
    gutter(ctx, line, row, block);
    ctx.clipped(room, |ctx| bands(ctx, text, row));
}

/// What stands over the row's text: what a fold hides, faults, the caret, the blame.
pub(super) fn over(ctx: &mut Ctx, (_, text, room): Placed, (row, block): (&Marked, Option<&Row>)) {
    if row.empty || matches!(row.kind, RowKind::Gap(_)) {
        return;
    }
    let marks = row.marks;
    let end = sized(text, ctx.cell.width, (row.cells, 0)).x;
    ctx.clipped(room, |ctx| {
        if let Some((true, lines, _)) = marks.outline.fold {
            let said = match lines {
                1 => "⋯ 1 line".to_string(),
                many => format!("⋯ {many} lines"),
            };
            Badge::new(&said, Role::Faint).at(ctx, text, end + ctx.tokens.md);
        }
        for (from, to, severity) in &marks.faults {
            let color = ctx.styles.fault(*severity);
            wavy(ctx, text, cells_of(ctx, (*from, *to)), color);
        }
        match (marks.caret, block) {
            (Some(column), Some(letters)) => overlay::block(ctx, text, letters, column),
            (Some(column), None) => {
                let x = sized(text, ctx.cell.width, (column, 0)).x;
                caret_bar(ctx, x, text, ctx.styles.caret());
            }
            (None, _) => {}
        }
        if let Some(said) = row.blame {
            blamed(ctx, (text, room), row.cells, said);
        }
    });
}

/// The change bar at the line's edge, its number, and the caret that folds the block it opens.
fn gutter(ctx: &mut Ctx, line: Rect, row: &Marked, block: Block) {
    let marks = row.marks;
    if let Some(mark) = marks.mark {
        let edge = strip(line, 0.0, ctx.tokens.xs - ctx.tokens.hairline);
        Panel::default()
            .ground(ctx.styles.mark(mark))
            .draw(ctx, edge);
    }
    let mut style = ctx.styles.code(Role::Ghost);
    let worst = marks.faults.iter().map(|(_, _, severity)| *severity).min();
    if let Some(severity) = worst {
        style.color = ctx.styles.fault(severity);
    }
    for (at, number) in row.numbers.iter().enumerate() {
        let cell = block.cell(ctx, line, at);
        let wide = ctx.measure(number, &style);
        text_row(ctx, cell, cell.w - wide, number, style);
    }
    if let Some((folded, _, opens)) = marks.outline.fold {
        let room = block.folding(ctx, line);
        let mut slot = room;
        caret(ctx, &mut slot, (!folded, ctx.tokens.small), Role::Faint);
        ctx.hit(room, Target::Block(opens));
    }
}

/// The guides down the indent, the caret's word, the changed words, what a search found, the selection.
fn bands(ctx: &mut Ctx, text: Rect, row: &Marked) {
    let marks = row.marks;
    let (guide, thin) = (ctx.styles.guide(), ctx.tokens.hairline);
    for column in &marks.outline.guides {
        let down = strip(text, at(ctx, *column), thin);
        Panel::default().ground(guide).draw(ctx, down);
    }
    let occurs = ctx.styles.occurs();
    for one in &marks.outline.occurs {
        text_band(ctx, text, cells_of(ctx, *one), occurs);
    }
    if let Some(color) = ctx.styles.word(row.kind, marks.mark) {
        for one in &marks.words {
            text_band(ctx, text, cells_of(ctx, *one), color);
        }
    }
    let found = ctx.styles.found();
    for one in &marks.found {
        text_band(ctx, text, cells_of(ctx, *one), found);
    }
    if let Some((from, to, through)) = marks.held {
        let (start, mut end) = cells_of(ctx, (from, to));
        if through {
            end += ctx.cell.width;
        }
        let held = ctx.styles.held();
        text_band(ctx, text, (start, end), held);
    }
    if let Some(one) = marks.standing {
        let standing = ctx.styles.standing();
        text_band(ctx, text, cells_of(ctx, one), standing);
    }
}

/// Who last changed the line, three cells past its end; a click on its sha opens the commit.
fn blamed(
    ctx: &mut Ctx,
    (text, room): (Rect, Rect),
    ends: usize,
    (said, sha): (&str, Option<&str>),
) {
    let mut style = ctx.styles.source(Role::Text);
    style.color = ctx.styles.syntax(Capture::Comment);
    let first = ends + 3;
    let shown = sized(text, ctx.cell.width, (first, width(said)));
    text_row(ctx, shown, 0.0, said, style);
    let Some(sha) = sha else {
        return;
    };
    let before = width(&said[..said.rfind(' ').map_or(0, |space| space + 1)]);
    let short = sized(text, ctx.cell.width, (first + before, width(said) - before));
    let on = short.intersect(room);
    if on.w > 0.0 {
        ctx.hit(on, Target::Blamed(sha.to_string()));
    }
}

/// How far cell `column` stands from the text's start.
fn at(ctx: &Ctx, column: usize) -> f32 {
    column as f32 * ctx.cell.width
}

/// Where the cells `from` to `to` stand from the text's start.
fn cells_of(ctx: &Ctx, (from, to): (usize, usize)) -> (f32, f32) {
    (at(ctx, from), at(ctx, to))
}

/// Whether the code that has the keys draws its caret as NORMAL's block.
pub(super) fn blocked(app: &AppState, ui: &Ui) -> bool {
    ui.region(app) == Region::Code && ui.key_mode(app) == KeyMode::Normal
}
