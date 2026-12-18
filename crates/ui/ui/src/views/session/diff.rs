//! The diff tab: the open file as rows, its two gutters and its colours.

mod blame;
pub(crate) mod blocks;
pub(crate) mod completion;
pub(crate) mod diffed;
pub(crate) mod faults;
pub(crate) mod finder;
mod header;
mod held;
pub(crate) mod lined;
mod map;
pub(crate) mod moded;
mod offers;
pub(crate) mod popup;
mod row;
mod scroll;
pub(crate) mod shown;
mod surface;
pub(crate) mod wrap;
pub(crate) mod wrapping;

use groove_controllers::AppState;
use groove_controllers::workspace::Slot;
use groove_controllers::workspace_service::Diffed;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::views::session::Face;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;

pub use blame::Spot;
pub(crate) use blame::{rested, spot};
pub(crate) use held::held;
pub(crate) use map::total as rows_of;
pub use popup::Pointed;
pub(crate) use row::gap_at;
pub(crate) use row::{edited, is_read, line_at, text_at};
pub(crate) use scroll::scrolled;

/// The change the pane drawn, or the one with the keys, shows.
pub(crate) fn diffed<'a>(app: &'a AppState, ui: &Ui) -> &'a Diffed {
    app.workspace.diff(ui.session.slot(app))
}

/// Whether nothing writes to what the pane shows: a commit, a drift or a cluster write's change.
pub(crate) fn readonly(app: &AppState, ui: &Ui) -> bool {
    ui.session.slot(app) != Slot::Worktree || app.workspace.readonly()
}

/// The surface's rows with their numbers, and the find bar.
fn rows(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    surface::rows(ctx, body, app, ui);
}

/// The buffer the editor shows, whole, in `body`: what an object's YAML tab draws.
pub(crate) fn editor(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    rows(ctx, body, app, ui);
    let code = crate::hit::Scroller::Code(ui.session.surface());
    let extent = ctx.app.hits.extent(code);
    let offset = ui.session.scroll().min(extent);
    if let Some(track) = groove_ui_kit::widgets::scrollbar(ctx, body, (offset, extent)) {
        ctx.hit(track, crate::hit::Target::Thumb(code));
    }
}

/// What the file view has to say instead of rows: nothing open, or too long to show.
fn whole_file(app: &AppState, ui: &Ui) -> Option<bool> {
    if ui.session.face() != Face::File {
        return None;
    }
    match app.workspace.active() {
        Some(file) => file.long.then_some(true),
        None => Some(false),
    }
}

fn said(ctx: &mut Ctx, area: Rect, text: &str) {
    let room = area.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let [line, _] = column_in(room, [Spec::default().height(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, line);
}

/// What the middle says with nothing to show.
fn hint(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), area: Rect) {
    let files = super::files::changed(app, ui.session.slot(app)).len();
    let text = match files {
        0 => "No change in this worktree.".to_string(),
        _ => "Reading the change\u{2026}".to_string(),
    };
    said(ctx, area, &text);
}
