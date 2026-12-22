//! A key in an input: INSERT types and edits as the code does, NORMAL moves on the code's keys.

use groove_controllers::{Command, workspace};
use groove_types::{Edit, Motion};

use super::super::{Key, Modifiers};
use super::texted::{self, Texted};
use super::worded::asked_of_note;
use crate::Region;
use crate::components::Input;
use crate::keymap::{Keymap, Normal, normal, prefixes, shifted};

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

/// Esc in `input`: true when it only left INSERT or VISUAL, so its owner keeps it open.
pub(super) fn escaped(input: &mut Input) -> bool {
    (input.pending, input.count) = (String::new(), None);
    if input.visual().is_some() {
        input.set_normal();
        input.edit(&Edit::Move(Motion::To(input.caret())));
        return true;
    }
    if input.normal() {
        input.set_insert();
        return false;
    }
    input.set_normal();
    if let Some(back) = texted::settled(input.buffer()) {
        input.edit(&back);
    }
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

/// The code's NORMAL and VISUAL keys on `input`, each line its own prefix and count.
fn moved((key, mods): (Key, Modifiers), input: &mut Input) -> Took {
    let arrow = match key {
        Key::Left => Some(Normal::Left),
        Key::Right => Some(Normal::Right),
        Key::Home => Some(Normal::LineStart),
        Key::End => Some(Normal::LineEnd),
        _ => None,
    };
    let Some(act) = act_of((key, mods), input).or(arrow) else {
        return Took::default();
    };
    let times = input.count.take().unwrap_or(1);
    match act {
        Normal::Insert => input.set_insert(),
        Normal::Visual(rows) => {
            let now = input.visual();
            input.set_visual((now != Some(rows)).then_some(rows));
            if input.visual().is_some() {
                return texted_on(act, input, times);
            }
        }
        Normal::Left | Normal::Right | Normal::LineStart | Normal::LineEnd
            if input.visual().is_none() =>
        {
            let motion = match act {
                Normal::Left => Motion::Left,
                Normal::Right => Motion::Right,
                Normal::LineStart => Motion::LineStart,
                _ => Motion::LineEnd,
            };
            input.edit(&Edit::Move(motion));
        }
        Normal::Up | Normal::Down if !input.many() => {}
        act => return texted_on(act, input, times),
    }
    Took::default()
}

/// What the text keys do on `input`, done there.
fn texted_on(act: Normal, input: &mut Input, times: usize) -> Took {
    let visual = input.visual();
    let done = texted::acted(act, input.buffer(), (visual, times))
        .or_else(|| texted::vertical(act, input.buffer(), (visual, times)));
    match done {
        Some(Texted::Edits(edits)) => edits.iter().for_each(|one| {
            input.edit(one);
        }),
        Some(Texted::Copy(text)) => {
            if visual.is_some() {
                input.set_normal();
            }
            let sent = vec![Command::Workspace(workspace::Command::CopyText { text })];
            return Took {
                changed: false,
                sent,
            };
        }
        Some(Texted::Type(edits)) => {
            edits.iter().for_each(|one| {
                input.edit(one);
            });
            input.set_insert();
        }
        None => {}
    }
    Took::default()
}

/// The act `key` stands for after the prefix `input` waits on; `None` while a prefix or a count grows.
fn act_of((key, mods): (Key, Modifiers), input: &mut Input) -> Option<Normal> {
    let pending = std::mem::take(&mut input.pending);
    if let (Some(seek), Key::Char(letter)) = (super::counts::seeking(Region::Code, &pending), key) {
        return Some(Normal::Sought(seek, letter));
    }
    if pending.is_empty() && !mods.ctrl && super::counts::counted(&mut input.count, key) {
        return None;
    }
    if let (Key::Char(next), false) = (key, mods.ctrl) {
        let typed = format!("{pending}{next}");
        if prefixes(Region::Code, &typed) {
            input.pending = typed;
            return None;
        }
    }
    let act = normal(Region::Code, (&pending, key), mods.ctrl)?;
    let act = if mods.shift { shifted(act) } else { act };
    if let (Normal::Seeking(_), Key::Char(first)) = (act, key) {
        input.pending = first.to_string();
        return None;
    }
    Some(act)
}
