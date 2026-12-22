//! NORMAL on the diff and the file: walk the drawn rows, fold on `space`.

use groove_controllers::workspace::Way;
use groove_controllers::workspace_service::{column_of, display_of};
use groove_controllers::{AppState, Command};
use groove_types::{Caret, Edit, Motion};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::editor::Editing;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::session::diff::{self, blocks, edited, line_at, text_at};

/// What a NORMAL key does on the code; `None` hands it to the editor's own moves.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let caret = edited(app, ui)?.buffer.caret();
    let now = diff::held(app, ui).or_else(|| here(ui, app, caret))?;
    let times = ui.count.unwrap_or(1);
    match act {
        Normal::Down | Normal::Up => {
            let total = diff::rows_of(app, ui);
            let to = match act == Normal::Down {
                true => (now + times).min(total.saturating_sub(1)),
                false => now.saturating_sub(times),
            };
            match to == now {
                true => Some(Vec::new()),
                false => stepped(ui, app, seen, (to, caret)),
            }
        }
        Normal::Sight(part) => {
            let to = crate::input::follow::sighted(ui, seen, part.share())?;
            let to = to.min(diff::rows_of(app, ui).saturating_sub(1));
            stepped(ui, app, seen, (to, caret))
        }
        Normal::Scroll(part) => {
            crate::input::follow::placed_row(ui, seen, now, part.share());
            Some(Vec::new())
        }
        Normal::Fold | Normal::FoldOpen | Normal::FoldClose => {
            let (target, open) = folds(app, ui, now)?;
            match (act, open) {
                (Normal::FoldOpen, true) | (Normal::FoldClose, false) => Some(Vec::new()),
                _ => Some(crate::input::pointer::pressed(target, ui, app, seen)),
            }
        }
        _ => None,
    }
}

fn here(ui: &Ui, app: &AppState, caret: Caret) -> Option<usize> {
    crate::input::follow::row_of(ui, app, caret).map(|row| row as usize)
}

/// The drawn row `to`: the caret onto its line, or the row held where none stands.
fn stepped(
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
    (to, caret): (usize, Caret),
) -> Option<Vec<Command>> {
    let surface = ui.session.surface();
    let face = ui.session.face();
    let editing = Editing::keyed(app, ui)?;
    let Some((path, line, from)) = line_at(app, ui, face, to) else {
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

/// What `space` opens or closes on a row: a gap, a scope.
fn folds(app: &AppState, ui: &Ui, row: usize) -> Option<(Target, bool)> {
    if diff::gap_at(app, ui, row) {
        return Some((Target::Gap { row, way: Way::All }, false));
    }
    let (_, line, _) = line_at(app, ui, ui.session.face(), row)?;
    let opens = blocks::opens(&blocks::of(app, ui), &blocks::folded(app, ui), line);
    opens.map(|(shut, _)| (Target::Block(line), !shut))
}
