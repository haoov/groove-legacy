//! The Kubernetes chords while the middle has the keys, and typing in its searches.

use groove_controllers::{AppState, Command};

use super::super::{Key, Modifiers};
use super::inputs::{escaped, typing};
use crate::grid::key_of;
use crate::keymap::{Action, Keymap};
use crate::views::session::resources::ObjectView;
use crate::{Focus, Ui};

/// The list's find bar; `None` for any other chord.
pub(super) fn chord(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
) -> Option<Vec<Command>> {
    let shown = ui.focus == Focus::Middle;
    let (open, true) = (app.session.selected()?, shown) else {
        return None;
    };
    let up = ui.session.view.kube() && open.holds_clusters();
    let held = &mut ui.session.resources;
    if !up || !keymap.is(Action::Find, key, mods) {
        return None;
    }
    if held.showing.is_none() {
        (held.finding, held.typing) = (true, true);
        return Some(Vec::new());
    }
    let tab = held
        .tab_mut()
        .filter(|one| one.view == ObjectView::Resources)?;
    tab.link.read(app)?.app.as_ref()?;
    (tab.argo.finding, tab.argo.typing) = (true, true);
    Some(Vec::new())
}

/// An Application's find bar has the keys: Enter gives them back; Esc too, and shuts an empty bar.
pub(super) fn in_argo((key, mods): (Key, Modifiers), ui: &mut Ui, keymap: &Keymap) -> Vec<Command> {
    let Some(tab) = ui.session.resources.tab_mut() else {
        return Vec::new();
    };
    let argo = &mut tab.argo;
    match key {
        Key::Enter => argo.typing = false,
        Key::Escape if escaped(&mut argo.search) => {}
        Key::Escape => {
            argo.finding &= !argo.search.is_empty();
            argo.typing = false;
        }
        key => {
            let took = typing((key, mods), &mut argo.search, keymap);
            if took.changed {
                tab.place = Default::default();
            }
            return took.sent;
        }
    }
    Vec::new()
}

/// A Resources search has the keys: Enter gives them back; Esc too, and shuts an empty find bar.
pub(super) fn in_resources(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
) -> Vec<Command> {
    let held = &mut ui.session.resources;
    match key {
        Key::Enter => {
            held.typing = false;
            let first = crate::views::session::resources::row_uids(app, ui)
                .into_iter()
                .next();
            let place = &mut ui.session.resources.place;
            (place.held, place.scroll) = (first.map(|uid| (key_of(&uid), 0, 0)), 0.0);
        }
        Key::Escape if escaped(&mut held.search) => {}
        Key::Escape => {
            held.finding &= !held.search.is_empty();
            held.typing = false;
        }
        key => {
            let took = typing((key, mods), &mut held.search, keymap);
            if took.changed {
                search_changed(ui);
            }
            return took.sent;
        }
    }
    Vec::new()
}

/// The list search's text changed: the rows back at the top.
pub(in crate::input) fn search_changed(ui: &mut Ui) {
    ui.session.resources.place.scroll = 0.0;
}
