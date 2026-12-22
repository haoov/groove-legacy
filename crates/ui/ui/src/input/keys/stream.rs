//! NORMAL on a log: `k` from its first line onto the rows pinned over it, and those rows walked.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::editor::Editing;
use crate::grid::Pane;
use crate::hit::Hits;
use crate::keymap::Normal;
use crate::views::session::stream::{JobPane, LogPane, banded};

/// What the key does on a log's pinned rows, or from its first line onto them; `None` elsewhere.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    match Editing::keyed(app, ui)? {
        Editing::Log(_) => on::<LogPane>(act, ui, app, seen),
        Editing::Job => on::<JobPane>(act, ui, app, seen),
        _ => None,
    }
}

fn on<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if banded(P::place(ui).held) {
        let done = super::grid::keyed::<P>(act, ui, app, seen);
        return done.or_else(|| (!crate::keymap::passes(act)).then(Vec::new));
    }
    let first = Editing::keyed(app, ui)?.editor(app)?.buffer.caret().line == 0;
    if act != Normal::Up || !first {
        return None;
    }
    let key = {
        let grid = P::grid(app, ui, P::laid(seen.0).cols)?;
        grid.key_at(grid.pinned.checked_sub(1)?)?
    };
    Some(P::hold(ui, app, Some(key)))
}
