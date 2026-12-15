//! The keys of the panes that are not a bar: the code, the sidebar, the box, the rail.

use groove_controllers::{AppState, Command, session, workspace};
use groove_types::{Edit, Motion};

use super::super::{Key, Modifiers};
use crate::Ui;
use crate::editor::Editing;
use crate::keymap::{Action, Keymap};

/// The open buffer takes the keystroke: a motion, a change, or a save.
pub(super) fn in_file(
    key: Key,
    mods: Modifiers,
    (ui, app): (&Ui, &AppState),
    keymap: &Keymap,
) -> Vec<Command> {
    let Some(editing) = Editing::keyed(app, ui) else {
        return Vec::new();
    };
    if keymap.is(Action::Hover, key, mods) {
        return hover_here(&editing, app).into_iter().collect();
    }
    if keymap.is(Action::Complete, key, mods) && editing == Editing::File {
        return vec![Command::Workspace(workspace::Command::Complete)];
    }
    if mods.ctrl || mods.alt {
        return bound(&editing, keymap, key, mods).into_iter().collect();
    }
    let edit = match key {
        Key::Char(c) if !mods.alt => Edit::Insert(c.to_string()),
        Key::Enter => Edit::Newline,
        Key::Tab => Edit::Indent,
        Key::Backspace => Edit::Backspace,
        Key::Delete => Edit::Delete,
        _ => {
            let down = key == Key::Down;
            let wrapped = matches!(key, Key::Up | Key::Down)
                .then(|| along(app, ui, down).or_else(|| shown(app, ui, down)))
                .flatten();
            return moved(&editing, (key, mods), wrapped).into_iter().collect();
        }
    };
    vec![editing.edit(edit)]
}

/// Up or down a row of a wrapped line rather than a whole line; `None` while nothing wraps.
fn along(app: &AppState, ui: &Ui, down: bool) -> Option<Motion> {
    use crate::views::session::diff::{edited, text_at, wrapping};
    use groove_controllers::workspace_service::{column_of, display_of};
    if ui.session.face() != crate::views::session::Face::File {
        return None;
    }
    let (starts, cols) = wrapping::wrap_of(app, ui)?;
    let editor = edited(app, ui)?;
    let caret = editor.buffer.caret();
    let (text, width) = text_at((app, ui), &editor.path, caret.line)?;
    let display = display_of(&text, caret.column, width);
    let (line, at) = wrapping::stepped(&starts, cols, (caret.line, display), down)?;
    let (text, width) = text_at((app, ui), &editor.path, line)?;
    Some(Motion::To(groove_types::Caret::new(
        line,
        column_of(&text, at, width),
    )))
}

/// On the diff, the next line up or down that a row shows; a gap's lines are skipped.
fn shown(app: &AppState, ui: &Ui, down: bool) -> Option<Motion> {
    use crate::views::session::Face;
    if !matches!(ui.session.face(), Face::Stream(_)) {
        return None;
    }
    let buffer = crate::views::session::diff::edited(app, ui)?.buffer;
    let line = buffer.caret().line;
    let edge = if down {
        line + 1 >= buffer.lines()
    } else {
        line == 0
    };
    match away(app, ui, down, 1)? {
        Motion::To(to) if to.line.abs_diff(line) == 1 || edge => None,
        motion => Some(motion),
    }
}

/// The caret `count` shown lines up or down, half a page in NORMAL.
pub(super) fn paged(app: &AppState, ui: &Ui, down: bool, count: usize) -> Option<Command> {
    let editing = Editing::keyed(app, ui)?;
    Some(editing.edit(Edit::Move(away(app, ui, down, count)?)))
}

/// `count` lines up or down that the surface shows, kept on the last one there is.
fn away(app: &AppState, ui: &Ui, down: bool, count: usize) -> Option<Motion> {
    use crate::views::session::{Face, diff::edited};
    let editor = edited(app, ui)?;
    let caret = editor.buffer.caret();
    let lines: Vec<usize> = match ui.session.face() {
        Face::File => (0..editor.buffer.lines().max(1)).collect(),
        Face::Stream(_) => {
            let file = app.workspace.changes.get(&editor.path)?;
            let gap = |row: &groove_types::Row| matches!(row.kind, groove_types::RowKind::Gap(_));
            let shown = file.rows().filter(|row| !gap(row));
            shown
                .filter_map(|row| row.new)
                .map(|one| one as usize)
                .collect()
        }
    };
    let next = match down {
        true => lines
            .iter()
            .filter(|one| **one > caret.line)
            .take(count)
            .last(),
        false => lines
            .iter()
            .rev()
            .filter(|one| **one < caret.line)
            .take(count)
            .last(),
    };
    let next = next.copied().unwrap_or(caret.line);
    Some(Motion::To(groove_types::Caret::new(next, caret.column)))
}

/// A motion, extending what the caret holds while shift is down.
fn moved(
    editing: &Editing,
    (key, mods): (Key, Modifiers),
    wrapped: Option<Motion>,
) -> Option<Command> {
    let motion = match key {
        Key::Up | Key::Down if wrapped.is_some() => wrapped?,
        Key::Left => Motion::Left,
        Key::Right => Motion::Right,
        Key::Up => Motion::Up,
        Key::Down => Motion::Down,
        Key::Home => Motion::LineStart,
        Key::End => Motion::LineEnd,
        _ => return None,
    };
    let edit = match mods.shift {
        true => Edit::Extend(motion),
        false => Edit::Move(motion),
    };
    Some(editing.edit(edit))
}

/// What the servers say of the symbol under the caret of the open file.
fn hover_here(editing: &Editing, app: &AppState) -> Option<Command> {
    let open = app
        .workspace
        .active()
        .filter(|_| *editing == Editing::File)?;
    Some(Command::Workspace(workspace::Command::Hover {
        path: open.path.clone(),
        at: open.new.caret(),
        caret: true,
    }))
}

/// What a bound chord asks of the buffer.
fn bound(editing: &Editing, keymap: &Keymap, key: Key, mods: Modifiers) -> Option<Command> {
    let is = |action| keymap.is(action, key, mods);
    match () {
        _ if is(Action::Save) => editing.save(),
        _ if is(Action::Undo) => Some(editing.edit(Edit::Undo)),
        _ if is(Action::Redo) => Some(editing.edit(Edit::Redo)),
        _ if is(Action::SelectAll) => Some(editing.edit(Edit::SelectAll)),
        _ if is(Action::Copy) => Some(editing.copy(false)),
        _ if is(Action::Cut) => Some(editing.copy(true)),
        _ if is(Action::Paste) => editing.paste(),
        _ => None,
    }
}

/// The sidebar's list.
pub(super) fn in_sidebar(
    (key, _mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    seen: (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<Command> {
    super::listed::in_list(key, ui, app, seen)
}

/// Up and down select a session, Enter goes to its workspace.
pub(super) fn in_rail(key: Key, ui: &mut Ui, app: &AppState, half: usize) -> Vec<Command> {
    if key == Key::Enter {
        ui.focus = crate::Focus::Middle;
        return Vec::new();
    }
    let shown = crate::views::rail::shown(app, &ui.rail);
    let selected = app.session.selected.as_ref();
    let at = shown
        .iter()
        .position(|open| Some(&open.session.id) == selected);
    let Some(open) = stepped(key, at, (shown.len(), half)).and_then(|next| shown.get(next)) else {
        return Vec::new();
    };
    vec![Command::Session(session::Command::Select {
        session: open.session.id.clone(),
    })]
}

/// The row a key steps to from `at` in a list of `len`, half a page being `half` rows.
pub(super) fn stepped(key: Key, at: Option<usize>, (len, half): (usize, usize)) -> Option<usize> {
    let last = len.saturating_sub(1);
    match (key, at) {
        (Key::Home, _) => (len > 0).then_some(0),
        (Key::End, _) => len.checked_sub(1),
        (Key::Up, Some(at)) => Some(at.saturating_sub(1)),
        (Key::Down, Some(at)) => Some((at + 1).min(last)),
        (Key::PageUp, Some(at)) => Some(at.saturating_sub(half)),
        (Key::PageDown, Some(at)) => Some((at + half).min(last)),
        (Key::Up | Key::Down | Key::PageUp | Key::PageDown, None) => (len > 0).then_some(0),
        _ => None,
    }
}

/// Half the rail's rows that stand in its panel.
pub(super) fn rail_half(ui: &Ui, metrics: groove_ui_kit::base::ctx::Metrics) -> usize {
    let tall = crate::layout::Layout::of(metrics, ui).sessions.h;
    halved(tall, crate::views::rail::item::height(&metrics.tokens()))
}

/// Half the rows of `row` tall that stand in `tall`, one at least.
pub(super) fn halved(tall: f32, row: f32) -> usize {
    ((tall / row / 2.0) as usize).max(1)
}

/// The rail opened and given the keys, or folded away under the agent when it has them.
pub(super) fn rail(ui: &mut Ui) {
    let held = !ui.rail.stowed && ui.focus == crate::Focus::Rail;
    ui.rail.stowed = held;
    ui.focus = match held {
        true => crate::Focus::Middle,
        false => crate::Focus::Rail,
    };
}
