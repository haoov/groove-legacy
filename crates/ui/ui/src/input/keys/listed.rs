//! The sidebar's rows from the keyboard: the grid's keys walk them, Enter does what a click
//! does and gives a file the keys, space does it and keeps them, Left and Right fold.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::mark::Mark;

use super::super::Key;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::grid::{Pane, Row};
use crate::views::session::aside::{AsidePane, Side, chosen_row, side};
use crate::{Focus, Ui};

/// A key that reaches the sidebar as itself.
pub(super) fn in_list(
    key: Key,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let act = match key {
        Key::Enter => return entered(ui, app, seen),
        Key::Char(' ') => return kept(ui, app, seen),
        Key::PageDown => Some(Normal::HalfDown),
        Key::PageUp => Some(Normal::HalfUp),
        Key::Home => Some(Normal::Top),
        Key::End => Some(Normal::Bottom),
        key => super::grid::bare(key),
    };
    act.and_then(|act| acted(act, ui, app, seen))
        .unwrap_or_default()
}

/// What a NORMAL act does on the sidebar's rows; none on the Graphs' own body. A first step
/// with no row held stands on what the middle shows.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if side(app, ui) == Side::Graphs {
        return None;
    }
    let walks = matches!(act, Normal::Up | Normal::Down);
    if walks && AsidePane::place(ui).held.is_none() {
        let cols = AsidePane::laid(seen.0).cols;
        if let Some(key) = chosen_row(app, ui, cols) {
            AsidePane::place_mut(ui).held = Some(key);
            return Some(Vec::new());
        }
    }
    match act {
        Normal::Left | Normal::Right => Some(folded(act == Normal::Right, ui, app, seen)),
        Normal::Open => Some(kept(ui, app, seen)),
        act => super::grid::keyed::<AsidePane>(act, ui, app, seen),
    }
}

/// Enter: what a click on the held row does; a file hands the keys to the middle.
fn entered(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let target = super::grid::held::<AsidePane>(ui, app, seen.0);
    let file = matches!(target, None | Some(Target::File(_) | Target::OpenTab(_)));
    let sent = super::grid::keyed::<AsidePane>(Normal::Open, ui, app, seen);
    if file {
        ui.focus = Focus::Middle;
    }
    sent.unwrap_or_default()
}

/// Space: what a click on the held row does, the keys kept in the sidebar.
fn kept(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let focus = ui.focus;
    let sent = super::grid::keyed::<AsidePane>(Normal::Open, ui, app, seen);
    ui.focus = focus;
    sent.unwrap_or_default()
}

/// Left shuts the group the row heads or stands in, Right opens the one it heads.
fn folded(open: bool, ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let Some(row) = super::grid::held_row::<AsidePane>(ui, app, seen.0) else {
        return Vec::new();
    };
    let Some(fold) = &row.fold else {
        return Vec::new();
    };
    let folds = match (fold.head, open) {
        (true, open) => opened(&row) == Some(!open),
        (false, open) => !open,
    };
    match folds {
        true => super::grid::keyed::<AsidePane>(Normal::Fold, ui, app, seen).unwrap_or_default(),
        false => Vec::new(),
    }
}

/// Whether a group's head reads open, by its fold mark.
fn opened(row: &Row) -> Option<bool> {
    let marks = row.spans.iter().filter_map(|one| one.mark);
    marks
        .into_iter()
        .find(|(mark, _)| *mark == Mark::Down)
        .map(|(_, turn)| turn == 0)
}
