//! The session field that has the keys, while its mode is shown.

use groove_controllers::AppState;

use crate::views::session::View;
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
    let resources = mode.kube();
    let side = !session.folded;
    let naming = matches!(ui.focus, Focus::Middle | Focus::Sidebar);
    let noting = ui.focus == Focus::Middle;
    match () {
        _ if naming && side && session.naming.is_some() && mode == View::Files => {
            Some(Typed::Naming)
        }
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

/// The input that has the keys: the command line's, the find bar's, or a field's.
pub(crate) fn input_of<'a>(ui: &'a Ui, app: &AppState) -> Option<&'a crate::components::Input> {
    if ui.on_line() {
        return Some(&ui.agent.line().input);
    }
    if let Some(find) = ui.session.find.as_ref().filter(|one| one.typing) {
        return Some(&find.query);
    }
    let session = &ui.session;
    match keyed(ui, app)? {
        Typed::Naming => session.naming.as_ref().map(|one| &one.field),
        Typed::Noting => session.noting.as_ref().map(|one| &one.input),
        Typed::Search => Some(&session.resources.search),
        Typed::Planning => session.planning.as_ref().map(|one| &one.field),
        Typed::ArgoSearch => session.resources.tab().map(|tab| &tab.argo.search),
        Typed::Chart => None,
    }
}
