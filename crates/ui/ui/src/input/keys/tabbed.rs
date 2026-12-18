//! The chords that pick the session's view.

use groove_controllers::AppState;

use crate::Ui;
use crate::keymap::Action;

/// The view `action` names.
pub(super) fn tabbed(action: Action, ui: &mut Ui, app: &AppState) {
    use crate::views::session::{Mode, View};
    let offered = View::offered(app);
    let view = match action {
        Action::Overview => View::Overview,
        Action::AgentTab => View::Agent,
        Action::Diff => match ui.session.brought(Mode::Change, &offered) {
            Some(one) => one,
            None => return,
        },
        Action::Files => View::Files,
        Action::MrTab => View::Forge,
        Action::GraphsTab => View::Graphs,
        _ => View::KUBERNETES,
    };
    if !view.stands(&offered) {
        return;
    }
    ui.session.pick(view);
    ui.session.aside.rest.scroll = 0.0;
    ui.focus = crate::Focus::Middle;
}
