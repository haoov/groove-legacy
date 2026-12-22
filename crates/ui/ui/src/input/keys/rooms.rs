//! Where a NORMAL region stands, and its rows turned as a wheel turns them.

use groove_controllers::{AppState, Command};
use groove_gfx::Rect;
use groove_ui_kit::base::ctx::Metrics;

use super::super::Delta;
use crate::hit::{Hits, Target};
use crate::layout::Layout;
use crate::{Region, Ui};

/// The region turned as a wheel turns it, `down` pixels up the page.
pub(super) fn scrolled(
    down: f32,
    region: Region,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    let rect = room(ui, app, region, (hits, metrics));
    let point = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let delta = Delta::Pixels { across: 0.0, down };
    super::super::scroll::scroll(point, delta, ui, app, hits, metrics)
}

/// Where the region stands: the half with the keys when the middle is split.
pub(super) fn room(
    ui: &Ui,
    app: &AppState,
    region: Region,
    (hits, metrics): (&Hits, Metrics),
) -> Rect {
    let layout = Layout::of(metrics, ui);
    match region {
        Region::Rail => layout.sessions,
        Region::Sidebar => layout.sidebar,
        Region::Terminal => shell(app)
            .and_then(|one| hits.rect_of(&one))
            .unwrap_or(layout.manual),
        _ => hits
            .rect_of(&Target::Half(ui.session.view))
            .unwrap_or(layout.agent),
    }
}

/// The terminal's grid.
fn shell(app: &AppState) -> Option<Target> {
    let session = app.session.selected.as_ref()?;
    Some(Target::Shell(app.shell.held(session)?))
}
