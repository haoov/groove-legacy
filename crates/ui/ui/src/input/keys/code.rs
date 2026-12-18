//! NORMAL on the diff and the file: walk the drawn rows, fold on `space`, answer a thread.

use groove_controllers::workspace::Way;
use groove_controllers::workspace_service::{column_of, display_of};
use groove_controllers::{AppState, Command};
use groove_types::{Caret, Edit, Motion};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::editor::Editing;
use crate::hit::{Hits, NoteButton, Target};
use crate::keymap::Normal;
use crate::views::session::diff::{self, Inline, Slot, blocks, edited, line_at, text_at};

/// What a NORMAL key does on the code; `None` hands it to the editor's own moves.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let caret = edited(app, ui)?.buffer.caret();
    let cols = seen.0.wrap(ui.session.surface());
    let inline = Inline::of(app, ui, ui.session.face(), cols);
    let now = diff::held(app, ui).or_else(|| here(ui, app, seen.0, caret))?;
    match act {
        Normal::Down | Normal::Up => stepped(ui, app, seen, (now, caret, act == Normal::Down)),
        Normal::Fold => {
            let target = folds(app, ui, (&inline, cols), now)?;
            Some(crate::input::pointer::pressed(target, ui, app, seen))
        }
        Normal::Act(_) | Normal::Insert => {
            let thread = threaded(app, &inline, now)?;
            let button = match act {
                Normal::Act('x') => NoteButton::Resolve,
                Normal::Act('r') | Normal::Insert => NoteButton::Reply,
                _ => return None,
            };
            let target = Target::Note(thread, button);
            Some(crate::input::pointer::pressed(target, ui, app, seen))
        }
        _ => None,
    }
}

fn here(ui: &Ui, app: &AppState, hits: &Hits, caret: Caret) -> Option<usize> {
    crate::input::follow::row_of(ui, app, hits, caret).map(|row| row as usize)
}

/// One drawn row down or up: the caret onto a line, or the row held where none stands.
fn stepped(
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
    (now, caret, down): (usize, Caret, bool),
) -> Option<Vec<Command>> {
    let surface = ui.session.surface();
    let cols = seen.0.wrap(surface);
    let face = ui.session.face();
    let inline = Inline::of(app, ui, face, cols);
    let total = diff::rows_of(app, ui, cols);
    let mut to = now;
    loop {
        to = match down {
            true if to + 1 < total => to + 1,
            false if to > 0 => to - 1,
            _ => return Some(Vec::new()),
        };
        if inline.slot(to) != Slot::Pad {
            break;
        }
    }
    let editing = Editing::keyed(app, ui)?;
    let Some((path, line, from)) = line_at(app, ui, (face, cols), to) else {
        ui.session.held_row = Some((surface, to, caret));
        crate::input::follow::shown_row(ui, seen, to);
        return Some(Vec::new());
    };
    ui.session.held_row = None;
    let kept = ui
        .session
        .wanted
        .filter(|(on, _, left)| *on == surface && *left == caret);
    let display = kept.map_or_else(|| column(app, ui, caret), |(_, display, _)| display);
    let (text, width) = text_at((app, ui), &path, line)?;
    let wrapped = diff::wrapping::wrap_of(app, ui).map(|(_, cols)| cols);
    let inside = wrapped.map_or(display, |cols| inside(app, ui, (caret, display), cols));
    let end = text.trim_end_matches(['\n', '\r']).chars().count();
    let landed = Caret::new(line, column_of(&text, from + inside, width).min(end));
    ui.session.wanted = Some((surface, display, landed));
    Some(vec![editing.edit(Edit::Move(Motion::To(landed)))])
}

fn column(app: &AppState, ui: &Ui, caret: Caret) -> usize {
    let Some(editor) = edited(app, ui) else {
        return 0;
    };
    text_at((app, ui), &editor.path, caret.line)
        .map_or(0, |(text, width)| display_of(&text, caret.column, width))
}

/// The cell `display` of the caret's line stands on inside its wrapped row.
fn inside(app: &AppState, ui: &Ui, (caret, display): (Caret, usize), cols: usize) -> usize {
    let editor = edited(app, ui);
    let read = editor.and_then(|one| text_at((app, ui), &one.path, caret.line));
    let (text, width) = read.unwrap_or_default();
    crate::components::cells::Wrap::of(&text, width, cols)
        .at(display)
        .1
}

fn threaded(app: &AppState, inline: &Inline, row: usize) -> Option<String> {
    match inline.slot(row) {
        Slot::Note { at, .. } | Slot::Acts { at } => {
            app.delivery.shown.get(at).map(|one| one.thread.clone())
        }
        _ => None,
    }
}

/// What `space` opens or closes on a row: a resolved thread, a gap, a scope.
fn folds(app: &AppState, ui: &Ui, (inline, cols): (&Inline, usize), row: usize) -> Option<Target> {
    if let Some(thread) = threaded(app, inline, row) {
        return Some(Target::Note(thread, NoteButton::Fold));
    }
    let Slot::Code(at) = inline.slot(row) else {
        return None;
    };
    let marks = inline.marks(app, &[Slot::Code(at)]);
    if let Some((_, Some(thread))) = marks.first().and_then(|one| one.1.clone()) {
        return Some(Target::Note(thread, NoteButton::Fold));
    }
    if diff::gap_at(app, ui, at) {
        return Some(Target::Gap {
            row: at,
            way: Way::All,
        });
    }
    let (_, line, _) = line_at(app, ui, (ui.session.face(), cols), row)?;
    let opens = blocks::opens(&blocks::of(app, ui), &blocks::folded(app, ui), line);
    opens.map(|_| Target::Block(line))
}
