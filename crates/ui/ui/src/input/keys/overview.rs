//! NORMAL on the Overview: the grid's own keys on its pane.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::Hits;
use crate::keymap::Normal;
use crate::views::session::overview::moded::OverviewPane;

pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    super::grid::keyed::<OverviewPane>(act, ui, app, seen)
}
