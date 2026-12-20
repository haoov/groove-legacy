//! A key in an input: INSERT types and edits as the code does, NORMAL moves on the code's keys.

use groove_controllers::{Command, workspace};
use groove_types::{Edit, Motion};

use super::super::{Key, Modifiers};
use super::worded::asked_of_note;
use crate::Region;
use crate::components::Input;
use crate::keymap::{Keymap, Normal, normal};

/// What a key did: whether the text changed, and what goes to the clipboard.
#[derive(Default)]
pub(super) struct Took {
    pub changed: bool,
    pub sent: Vec<Command>,
}

/// `key` in `input`, other than Enter and Escape, which its owner answers.
pub(super) fn typing((key, mods): (Key, Modifiers), input: &mut Input, keymap: &Keymap) -> Took {
    if input.normal() {
        return moved((key, mods), input);
    }
    let asked = asked_of_note(input.buffer(), keymap, key, mods);
    let edit = asked.edit.map(|edit| match input.many() {
        true => edit,
        false => one_line(edit),
    });
    let changed = edit.is_some_and(|edit| input.edit(&edit));
    Took {
        changed,
        sent: asked.copied.into_iter().collect(),
    }
}

/// Esc in `input`: true when it only left INSERT, so its owner keeps it open.
pub(super) fn escaped(input: &mut Input) -> bool {
    if input.normal() {
        input.set_insert();
        return false;
    }
    input.set_normal();
    true
}

/// A one-line input's edit: a break typed as a space.
fn one_line(edit: Edit) -> Edit {
    match edit {
        Edit::Newline => Edit::Insert(" ".into()),
        Edit::Insert(text) => Edit::Insert(text.replace(['\n', '\r'], " ")),
        edit => edit,
    }
}

/// The code's NORMAL keys on `input`: a motion, `i` to type, `y` to copy.
fn moved((key, mods): (Key, Modifiers), input: &mut Input) -> Took {
    let motion = match normal(Region::Code, ("", key), mods.ctrl) {
        Some(Normal::Left) => Motion::Left,
        Some(Normal::Right) => Motion::Right,
        Some(Normal::Up) if input.many() => Motion::Up,
        Some(Normal::Down) if input.many() => Motion::Down,
        Some(Normal::Up) | Some(Normal::Down) => return Took::default(),
        Some(Normal::LineStart) => Motion::LineStart,
        Some(Normal::LineEnd) => Motion::LineEnd,
        Some(Normal::Insert) => {
            input.set_insert();
            return Took::default();
        }
        Some(Normal::Copy) => return copied(input),
        _ => match key {
            Key::Left => Motion::Left,
            Key::Right => Motion::Right,
            Key::Home => Motion::LineStart,
            Key::End => Motion::LineEnd,
            _ => return Took::default(),
        },
    };
    let edit = match mods.shift {
        true => Edit::Extend(motion),
        false => Edit::Move(motion),
    };
    input.edit(&edit);
    Took::default()
}

/// What the input has selected, else all it holds, to the clipboard.
fn copied(input: &Input) -> Took {
    let selected = input.buffer().selected();
    let text = match selected.is_empty() {
        true => input.text().to_string(),
        false => selected,
    };
    Took {
        changed: false,
        sent: vec![Command::Workspace(workspace::Command::CopyText { text })],
    }
}
