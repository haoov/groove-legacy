//! The Diff and Files modes: one file, its head on one band over its rows,
//! and a thin map of that file beside them, all on the ground.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::layout::{Spec, column_in, row_in};

use super::Inline;
use crate::Ui;
use crate::ctx::Ctx;

/// The middle in `area`, a gutter as the conversation's at its sides.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let mut column = area.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm));
    if let Some(one) = &app.workspace.commit {
        let [band, _, rest] = column_in(
            column,
            [
                Spec::tall(ctx.tokens.line),
                Spec::tall(ctx.tokens.sm),
                Spec::fill(),
            ],
        );
        column = rest;
        super::header::committed(ctx, band, one);
    }
    body(ctx, app, ui, column);
}

/// The Files mode: the open file's band over its rows, the thin map beside them.
pub fn file(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let mut column = area.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm));
    super::finder::above(ctx, &mut column, ui);
    let tall = |height: f32| Spec::default().height(height);
    let [band, _, body] = column_in(
        column,
        [tall(ctx.tokens.line), tall(ctx.tokens.sm), Spec::fill()],
    );
    let path = app.workspace.active().map(|one| one.path.as_str());
    super::header::written(ctx, band, app, path.unwrap_or_default());
    match super::whole_file(app, ui) {
        Some(true) => super::said(ctx, body, "Too long to show."),
        Some(false) => super::said(ctx, body, "Open a file in the sidebar."),
        None => mapped(ctx, app, ui, body),
    }
}

/// The rows in `body` with the thin map at their right.
fn mapped(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    let wide = |width: f32| Spec::default().width(width);
    let [body, _, map] = row_in(
        body,
        [Spec::fill(), wide(ctx.tokens.sm), wide(ctx.tokens.map_thin)],
    );
    let cols = super::surface::note_cols(ctx, body, app, ui);
    ctx.app.hits.wraps(ui.session.surface(), cols);
    let inline = Inline::of(app, ui, ui.session.face(), cols);
    super::map::draw(ctx, (map, body), app, ui, &inline);
    super::rows(ctx, body, app, ui, &inline);
}

/// The band and the file's rows in `column`, which the cluster write's band may stand over.
pub fn body(ctx: &mut Ctx, app: &AppState, ui: &Ui, mut column: Rect) {
    super::finder::above(ctx, &mut column, ui);
    let tall = |height: f32| Spec::default().height(height);
    let [band, _, body] = column_in(
        column,
        [tall(ctx.tokens.line), tall(ctx.tokens.sm), Spec::fill()],
    );
    super::header::changed(ctx, band, app, ui);
    if app.workspace.changes.is_empty() {
        return super::hint(ctx, app, body);
    }
    mapped(ctx, app, ui, body);
}
