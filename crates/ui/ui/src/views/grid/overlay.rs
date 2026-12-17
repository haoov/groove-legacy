//! What a pane paints over its rows each frame, from its state: the asked tint, where a drop lands.

use groove_gfx::Rect;
use groove_ui_kit::base::ground::Ground as Solid;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, ground};

use super::row::Row;
use crate::ctx::Ctx;
use crate::hit::Target;

/// The rows a pane marks, each by what it stands for.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Marks {
    /// The row a question stands on, tinted.
    pub asked: Option<Target>,
    /// The row a carried row lands over, or under when `true`.
    pub drop: Option<(Target, bool)>,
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
