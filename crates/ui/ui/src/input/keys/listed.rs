//! The sidebar's rows from the keyboard: the grid's keys walk them, enter does what a click
//! does and gives a file the keys, `o` does it and keeps them, `h` and `l` fold.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use super::super::Key;
use crate::grid::Pane;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::session::aside::{AsidePane, chosen_row};
use crate::views::session::{NameFor, Naming};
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
        Key::PageDown => Some(Normal::HalfDown),
        Key::PageUp => Some(Normal::HalfUp),
        Key::Home => Some(Normal::Top),
        Key::End => Some(Normal::Bottom),
        key => super::grid::bare(key),
    };
    act.and_then(|act| acted(act, ui, app, seen))
        .unwrap_or_default()
}

/// What a NORMAL act does on the sidebar's rows. A first step with no row held stands on what
/// the middle shows.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let walks = matches!(act, Normal::Up | Normal::Down);
    if walks && AsidePane::place(ui).held.is_none() {
        let cols = AsidePane::laid(seen.0).cols;
        if let Some(key) = chosen_row(app, ui, cols) {
            AsidePane::place_mut(ui).held = Some(key);
            return Some(Vec::new());
        }
    }
    match act {
        Normal::Left => super::grid::keyed::<AsidePane>(Normal::Out, ui, app, seen),
        Normal::Right => super::grid::keyed::<AsidePane>(Normal::FoldOpen, ui, app, seen),
        Normal::Open | Normal::Show => Some(kept(ui, app, seen)),
        Normal::Below | Normal::Beside => {
            let sent = super::grid::keyed::<AsidePane>(act, ui, app, seen);
            ui.focus = Focus::Middle;
            sent
        }
        Normal::Rename => Some(renamed(ui, app, seen.0)),
        Normal::CopyPath => Some(pathed(ui, app, seen.0)),
        Normal::Listing => {
            if crate::views::session::files::moded::diffing(ui) {
                ui.session.flat = !ui.session.flat;
            }
            Some(Vec::new())
        }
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

/// The path of the held file or folder, if one is held.
fn path_held(ui: &Ui, app: &AppState, hits: &Hits) -> Option<String> {
    match super::grid::held::<AsidePane>(ui, app, hits)? {
        Target::File(path) | Target::Dir(path) => Some(path),
        _ => None,
    }
}

/// The held file or folder named again in the worktree's tree.
fn renamed(ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    let browsing = crate::views::session::files::browsing(ui);
    if let Some(path) = path_held(ui, app, hits).filter(|_| browsing) {
        let name = crate::views::name_of(&path);
        *ui.session.naming = Some(Naming::new(NameFor::Rename, &path, name));
    }
    Vec::new()
}

/// The held file's path from the root of the disk.
fn pathed(ui: &Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    let (Some(path), Some(worktree)) = (path_held(ui, app, hits), app.session.selected_worktree())
    else {
        return Vec::new();
    };
    let text = format!("{}/{path}", worktree.path.trim_end_matches('/'));
    vec![Command::Workspace(workspace::Command::CopyText { text })]
}
