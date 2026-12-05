//! The session field that has the keys, while its mode is shown.

use groove_controllers::AppState;

use crate::views::session::View;
use crate::views::session::diff::noting_drawn;
use crate::views::session::resources::ObjectView;
use crate::{Focus, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Typed {
    Naming,
    Noting,
    Search,
    /// The find bar of an Application's resources.
    ArgoSearch,
    /// A step's words on the PLAN card.
    Planning,
    /// A chart's form on the Graphs mode.
    Chart,
}

/// The field typed in, while it is drawn; a hidden one keeps its text.
pub(super) fn keyed(ui: &Ui, app: &AppState) -> Option<Typed> {
    let session = &ui.session;
    let mode = session.view;
    let code = matches!(mode, View::Diff | View::Files);
    let resources = mode.kube();
    let side = !session.folded;
    let naming = matches!(ui.focus, Focus::Workspace | Focus::Sidebar);
    let noting = ui.focus == Focus::Workspace;
    match () {
        _ if naming && side && session.naming.is_some() && mode == View::Files => {
            Some(Typed::Naming)
        }
        _ if noting && code && noting_drawn(app, ui) => Some(Typed::Noting),
        _ if noting && mode == View::Forge && crate::views::session::mr::replying(app, ui) => {
            Some(Typed::Noting)
        }
        _ if resources && session.resources.typing && session.resources.tab().is_none() => {
            Some(Typed::Search)
        }
        _ if resources && argo_typing(ui) => Some(Typed::ArgoSearch),
        _ if noting && mode == View::Overview && session.planning.is_some() => {
            Some(Typed::Planning)
        }
        _ if mode == View::Graphs && session.graphs.form.is_some() => Some(Typed::Chart),
        _ => None,
    }
}

/// An Application's resources shown, their find bar typed in.
fn argo_typing(ui: &Ui) -> bool {
    let tab = ui.session.resources.tab();
    tab.is_some_and(|one| one.view == ObjectView::Resources && one.argo.typing)
}
