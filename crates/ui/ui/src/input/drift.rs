//! An Application's diff view landing on the file of the resource it was opened on.

use groove_controllers::AppState;
use groove_controllers::workspace::Slot;

use crate::Ui;
use crate::views::session::resources::ObjectView;
use groove_ui_kit::base::ctx::Metrics;

/// The landing let go once its file is focused, or once another view or mode shows.
pub(super) fn landed(ui: &mut Ui, app: &AppState, _: Metrics) {
    let shown = ui
        .session
        .shows_mode(crate::views::session::Mode::Kubernetes);
    let Some(tab) = ui.session.resources.tab_mut() else {
        return;
    };
    let Some(path) = tab.argo.landing.as_ref() else {
        return;
    };
    let focused = app.workspace.diff(Slot::Drift).changes.focused() == Some(path.as_str());
    if !shown || tab.view != ObjectView::Diff || focused {
        tab.argo.landing = None;
    }
}
