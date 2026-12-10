//! Keys on their way to a shell's terminal, as the bytes a terminal sends.

use groove_controllers::{AppState, Command};

use super::super::{Key, Modifiers};
use crate::{Focus, Ui};

/// A key at the manual section's selected terminal.
pub(super) fn to_shell(key: Key, mods: Modifiers, app: &AppState) -> Option<Command> {
    let session = app.session.selected.clone()?;
    let id = app.shell.shells(&session)?.focused()?;
    let bytes = encode(key, mods)?;
    Some(Command::Shell(groove_controllers::shell::Command::Send {
        session,
        id,
        bytes,
    }))
}

/// A key at the running command's block once clicked; its keys given back once nothing runs.
pub(super) fn to_run(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
) -> Option<Vec<Command>> {
    if ui.focus != Focus::Agent || !ui.agent.run_keys {
        return None;
    }
    let sent = running(key, mods, app);
    ui.agent.run_keys = sent.is_some();
    sent
}

fn running(key: Key, mods: Modifiers, app: &AppState) -> Option<Vec<Command>> {
    let session = app.session.selected.clone()?;
    let bound = app.shell.bound(&session)?;
    bound.shell.terminal.as_ref().filter(|one| one.running())?;
    let Some(bytes) = encode(key, mods) else {
        return Some(Vec::new());
    };
    let id = bound.id;
    let send = groove_controllers::shell::Command::Send { session, id, bytes };
    Some(vec![Command::Shell(send)])
}

/// The bytes a terminal sends for a key. `None` for a key a terminal has no word for.
pub fn encode(key: Key, mods: Modifiers) -> Option<Vec<u8>> {
    let bytes = match key {
        Key::Char(c) if mods.ctrl => vec![control(c)?],
        Key::Char(c) if mods.alt => {
            let mut b = vec![0x1b];
            b.extend(c.to_string().into_bytes());
            b
        }
        Key::Char(c) => c.to_string().into_bytes(),
        Key::Enter => b"\r".to_vec(),
        Key::Escape => b"\x1b".to_vec(),
        Key::Tab if mods.shift => b"\x1b[Z".to_vec(),
        Key::Tab => b"\t".to_vec(),
        Key::Backspace => b"\x7f".to_vec(),
        Key::Delete => b"\x1b[3~".to_vec(),
        Key::Up => b"\x1b[A".to_vec(),
        Key::Down => b"\x1b[B".to_vec(),
        Key::Right => b"\x1b[C".to_vec(),
        Key::Left => b"\x1b[D".to_vec(),
        Key::Home => b"\x1b[H".to_vec(),
        Key::End => b"\x1b[F".to_vec(),
        Key::PageUp => b"\x1b[5~".to_vec(),
        Key::PageDown => b"\x1b[6~".to_vec(),
    };
    Some(bytes)
}

/// `ctrl+a` is 0x01 … `ctrl+z` is 0x1a; `ctrl+[` `\` `]` `^` `_` follow.
fn control(c: char) -> Option<u8> {
    let c = c.to_ascii_lowercase();
    match c {
        'a'..='z' => Some(c as u8 - b'a' + 1),
        '[' => Some(0x1b),
        '\\' => Some(0x1c),
        ']' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '-' => Some(0x1f),
        ' ' | '2' | '@' => Some(0x00),
        _ => None,
    }
}
