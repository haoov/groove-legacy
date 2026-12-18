//! A pipeline job's log in the MR tab: the find bar over it, then its rows on the grid.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::Rect;

use crate::Ui;
use crate::ctx::Ctx;
use crate::views::grid::drawn;
use crate::views::session::stream::{JobPane, job};

/// The job's log in place of the MR, while one is open.
pub(super) fn draw(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), area: Rect) {
    let mut area = area;
    crate::views::session::diff::finder::above(ctx, &mut area, ui);
    _ = drawn::<JobPane>(ctx, app, ui, area);
}

/// Whether the job is one of this MR's pipeline.
pub(super) fn holds(read: &Snapshot, id: &str) -> bool {
    job::of(read, id).is_some()
}
