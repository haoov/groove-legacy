//! The keys of a code view's find: `/` opens it, `n` and `N` step through its hits.

use groove_controllers::{AppState, Command, workspace};
use groove_types::{Caret, Edit, Motion, Selection};

use super::super::{Key, Modifiers};
use super::inputs::typing;
use crate::hit::{Hits, Scroller};
use crate::input::follow::across_at;
use crate::keymap::{Keymap, Normal};
use crate::views::session::Face;
use crate::views::session::find::Finding;
use crate::{Focus, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// The find's keys while it is typed or its hits are marked: one `Escape` closes it.
pub(super) fn finding(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    keymap: &Keymap,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if let Some(commands) = super::resources::chord((key, mods), ui, app, keymap) {
        return Some(commands);
    }
    if !ui.session.finds() {
        return None;
    }
    let find = ui.session.find.as_mut()?;
    if ui.focus != Focus::Middle && !find.typing {
        return None;
    }
    match key {
        Key::Escape => ui.session.find = None,
        Key::Enter if find.typing => find.typing = false,
        key if find.typing => {
            let took = typing((key, mods), &mut find.query, keymap);
            let mut sent = took.sent;
            if took.changed {
                sent.extend(refound(ui, app, seen));
            }
            return Some(sent);
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// `/` and `n` or `N` on a code view: the find opened, or stepped to its next hit.
pub(super) fn slashed(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if !ui.session.finds() {
        return None;
    }
    match act {
        Normal::Search => ui.session.find = Some(Finding::open(ui.session.face())),
        Normal::Next | Normal::Previous => {
            ui.session.find.as_mut()?.step(act == Normal::Next);
            return Some(reached(ui, app, seen));
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// The find bar's text changed: its matches read again, the first one reached.
pub(in crate::input) fn refound(
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    searched(ui, app, ui.session.face());
    reached(ui, app, seen)
}

/// The matches read again for what the bar now holds.
fn searched(ui: &mut Ui, app: &AppState, view: crate::views::session::Face) {
    let query = ui
        .session
        .find
        .as_ref()
        .map(|find| find.query.text().to_string());
    let hits = crate::views::session::find::found(app, ui, view, &query.unwrap_or_default());
    let read = crate::views::session::find::read_of(app, ui);
    if let Some(find) = ui.session.find.as_mut() {
        (find.hits, find.view, find.at, find.read) = (hits, view, 0, read);
    }
}

/// The surface scrolled to centre the match it stands on, which it holds as a selection.
fn reached(ui: &mut Ui, app: &AppState, (hits, metrics): (&Hits, Metrics)) -> Vec<Command> {
    let Some(find) = ui.session.find.as_ref() else {
        return Vec::new();
    };
    let Some(hit) = find.here().cloned() else {
        return Vec::new();
    };
    let holds =
        crate::views::session::diff::edited(app, ui).is_some_and(|one| one.path == hit.path);
    let caret = hit.line.map(|line| Caret::new(line, hit.range.start));
    let wrapped = caret.filter(|_| holds && find.view == Face::File);
    let row = match wrapped.and_then(|one| crate::input::follow::row_of(ui, app, one)) {
        Some(row) => row as usize,
        None => match find.view {
            Face::File => hit.row,
            _ => crate::views::session::diff::wrapping::first_row(app, ui, hit.row),
        },
    };
    let same = holds || find.view != Face::File;
    let surface = ui.session.surface();
    *ui.session.scroll_mut() = centred(row, metrics.tokens().line, (hits, surface), same);
    let Some(at) = hit.line.map(|line| Caret::new(line, hit.range.start)) else {
        return Vec::new();
    };
    let end = Caret::new(at.line, hit.range.end);
    *ui.session.across_mut() = across_at(ui, app, (&hit.path, end), (hits, metrics));
    if app.workspace.readonly() && !holds {
        return Vec::new();
    }
    if !holds {
        let open = workspace::Command::OpenFile {
            path: hit.path,
            at: Some(Selection {
                anchor: at,
                head: end,
            }),
        };
        return vec![Command::Workspace(open)];
    }
    let editing = crate::editor::Editing::keyed(app, ui).unwrap_or(crate::editor::Editing::File);
    [Edit::Move(Motion::To(at)), Edit::Extend(Motion::To(end))]
        .into_iter()
        .map(|edit| editing.edit(edit))
        .collect()
}

/// The scroll that puts `row` in the middle of the rows drawn, within them when they are the same.
fn centred(
    row: usize,
    line: f32,
    (hits, surface): (&Hits, crate::views::session::Surface),
    same: bool,
) -> f32 {
    let tall = hits.code_rect(surface).map_or(0.0, |rows| rows.h);
    let top = row as f32 * line - (tall - line) / 2.0;
    match same {
        true => top.clamp(0.0, hits.extent(Scroller::Code(surface)).max(0.0)),
        false => top.max(0.0),
    }
}
