//! NORMAL's motions on the code: the editor's selection, its head on the cursor's letter.

use groove_controllers::workspace_service::Buffer;
use groove_controllers::{AppState, Command, workspace};
use groove_types::{Caret, Edit, Motion, Selection};
use groove_ui_kit::grid::motion::{self, Word};

use crate::Ui;
use crate::editor::Editing;
use crate::keymap::{Normal, Spot};

/// What a NORMAL motion does on the code; `None` when it is none of these.
pub(super) fn acted(act: Normal, ui: &Ui, app: &AppState) -> Option<Vec<Command>> {
    let editing = Editing::keyed(app, ui)?;
    let buffer = editing.editor(app)?.buffer;
    let selection = *buffer.selections().first()?;
    let head = selection.head;
    let here = letters(buffer, head.line);
    let to = |column: usize| vec![editing.edit(Edit::Move(Motion::To(Caret { column, ..head })))];
    let times = ui.count.unwrap_or(1);
    Some(match act {
        Normal::FirstLetter => to(motion::first_letter(&here)),
        Normal::Collapse => to(head.column),
        Normal::Copy => vec![copied(&editing, buffer, selection)],
        Normal::Sought(seek, letter) => {
            let mut found = None;
            for _ in 0..times {
                let from = found.unwrap_or(head.column);
                let Some(one) = motion::sought(&here, from, (seek, letter)) else {
                    break;
                };
                found = Some(one);
            }
            let chosen = |one| chose(&editing, head.line, (head.column, one));
            found.map_or_else(Vec::new, chosen)
        }
        Normal::Word(word) => {
            let landed = words(buffer, head, word, times);
            let chosen = |(line, anchor, at)| chose(&editing, line, (anchor, at));
            landed.map_or_else(Vec::new, chosen)
        }
        _ => return None,
    })
}

/// INSERT with the caret where `a`, `A` or `I` start typing.
pub(super) fn appended(spot: Spot, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    ui.switch_mode(app, crate::KeyMode::Insert);
    let Some(editing) = Editing::keyed(app, ui) else {
        return Vec::new();
    };
    let Some(buffer) = editing.editor(app).map(|one| one.buffer) else {
        return Vec::new();
    };
    let head = buffer.caret();
    let here = letters(buffer, head.line);
    let column = match spot {
        Spot::After => (head.column + 1).min(here.len()),
        Spot::LineEnd => here.len(),
        Spot::FirstLetter => motion::first_letter(&here),
    };
    vec![editing.edit(Edit::Move(Motion::To(Caret { column, ..head })))]
}

/// The letters of `line`, its break left out.
fn letters(buffer: &Buffer, line: usize) -> Vec<char> {
    let text = buffer.line(line).unwrap_or_default();
    text.trim_end_matches(['\n', '\r']).chars().collect()
}

/// Letters `from` to `to` of `line` selected, both kept, the head on `to`.
fn chose(editing: &Editing, line: usize, (from, to): (usize, usize)) -> Vec<Command> {
    let anchor = if to < from { from + 1 } else { from };
    let at = |column| Motion::To(Caret::new(line, column));
    vec![
        editing.edit(Edit::Move(at(anchor))),
        editing.edit(Edit::Extend(at(to))),
    ]
}

/// Where `w e b` land `times` over from the caret, as the line, the anchor and the cursor.
fn words(buffer: &Buffer, head: Caret, word: Word, times: usize) -> Option<(usize, usize, usize)> {
    let mut landed = None;
    for _ in 0..times {
        let (line, column) = landed.map_or((head.line, head.column), |(line, _, at)| (line, at));
        let Some(one) = worded(buffer, (line, column), word) else {
            break;
        };
        landed = Some(one);
    }
    landed
}

/// Where `w e b` land from `column` of `line`, or on the line after or before.
fn worded(
    buffer: &Buffer,
    (line, column): (usize, usize),
    word: Word,
) -> Option<(usize, usize, usize)> {
    if let Some((anchor, at)) = motion::word(&letters(buffer, line), column, word) {
        return Some((line, anchor, at));
    }
    let line = match word {
        Word::Back => line.checked_sub(1)?,
        _ => Some(line + 1).filter(|one| *one < buffer.lines())?,
    };
    let (anchor, at) = motion::reached(&letters(buffer, line), word).unwrap_or((0, 0));
    Some((line, anchor, at))
}

/// What `y` copies: the letters selected on one line, the head's own included; else the editor's selection.
fn copied(editing: &Editing, buffer: &Buffer, one: Selection) -> Command {
    let (anchor, head) = (one.anchor, one.head);
    if anchor.line != head.line {
        return editing.copy(false);
    }
    let here = letters(buffer, head.line);
    let (from, to) = match head.column >= anchor.column {
        true => (anchor.column, head.column + 1),
        false => (head.column, anchor.column),
    };
    let text = here[from.min(here.len())..to.min(here.len())]
        .iter()
        .collect();
    Command::Workspace(workspace::Command::CopyText { text })
}
