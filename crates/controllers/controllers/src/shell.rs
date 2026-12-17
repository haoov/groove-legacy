//! The `shell` controller: one function per user action on a session's own terminal.

mod pods;
mod sent;
mod start;

use groove_shell_service::Select;
use groove_types::{SessionId, Target};

use crate::{AppState, Services, Spawner};
pub(crate) use sent::damaged;
use start::open;

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `shell.open`: a login shell in the session's directory, in place of one that ended.
    Open {
        session: SessionId,
        cols: u16,
        rows: u16,
    },
    /// `shell.pod`: a shell in a pod's container, typed into the terminal; refused read-only.
    Pod {
        session: SessionId,
        pod: Box<Target>,
        container: Option<String>,
    },
    /// `shell.send`: bytes to the terminal, as typed.
    Send {
        session: SessionId,
        id: u64,
        bytes: Vec<u8>,
    },
    /// `shell.paste`: text typed at the terminal, bracketed when it asked.
    Paste {
        session: SessionId,
        id: u64,
        text: String,
    },
    /// `shell.resize`: the section's grid to the terminal.
    Resize {
        session: SessionId,
        id: u64,
        cols: u16,
        rows: u16,
    },
    /// `shell.scroll`: the wheel over a terminal, at the cell it stands on.
    Scroll {
        session: SessionId,
        id: u64,
        lines: i32,
        col: usize,
        row: usize,
    },
    /// `shell.select`: a selection of a terminal's grid, begun at a cell or carried to one.
    Select {
        session: SessionId,
        id: u64,
        col: usize,
        row: usize,
        kind: Select,
        from: bool,
    },
    /// `shell.click`: the left button on a terminal, for the program that reads it.
    Click {
        session: SessionId,
        id: u64,
        col: usize,
        row: usize,
        down: bool,
    },
    /// `shell.drag`: the pointer moved with the button down, for that same program.
    Drag {
        session: SessionId,
        id: u64,
        col: usize,
        row: usize,
    },
    /// `shell.copy`: what is selected on a terminal's grid, to the clipboard.
    Copy { session: SessionId, id: u64 },
    /// `shell.type`: a line typed at the terminal's next prompt, run or left to edit.
    Type {
        session: SessionId,
        text: String,
        cols: u16,
        rows: u16,
    },
}

impl Command {
    pub fn id(&self) -> &'static str {
        match self {
            Command::Open { .. } => "shell.open",
            Command::Pod { .. } => "shell.pod",
            Command::Send { .. } => "shell.send",
            Command::Paste { .. } => "shell.paste",
            Command::Resize { .. } => "shell.resize",
            Command::Scroll { .. } => "shell.scroll",
            Command::Select { .. } => "shell.select",
            Command::Click { .. } => "shell.click",
            Command::Drag { .. } => "shell.drag",
            Command::Copy { .. } => "shell.copy",
            Command::Type { .. } => "shell.type",
        }
    }
}

pub fn dispatch(
    command: Command,
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
) {
    match command {
        Command::Open {
            session,
            cols,
            rows,
        } => {
            login(state, services, spawner, session, (cols, rows));
        }
        Command::Pod {
            session,
            pod,
            container,
        } => pods::shell(state, services, spawner, (session, *pod, container)),
        Command::Type {
            session,
            text,
            cols,
            rows,
        } => typed(state, services, spawner, (session, text), (cols, rows)),
        Command::Copy { session, id } => {
            if let Some(terminal) = state.shell.terminal(&session, id) {
                crate::grid::copy(terminal, services, spawner);
            }
        }
        typed => to_terminal(state, typed),
    }
}

/// What goes straight to a running terminal: keys, a paste, its grid, the wheel.
fn to_terminal(state: &AppState, command: Command) {
    let (session, id) = match &command {
        Command::Send { session, id, .. }
        | Command::Paste { session, id, .. }
        | Command::Resize { session, id, .. }
        | Command::Scroll { session, id, .. }
        | Command::Select { session, id, .. }
        | Command::Click { session, id, .. }
        | Command::Drag { session, id, .. } => (session, *id),
        _ => return,
    };
    let Some(terminal) = state.shell.terminal(session, id) else {
        return;
    };
    let _ = match &command {
        Command::Send { bytes, .. } => terminal.write(bytes),
        Command::Paste { text, .. } => terminal.paste(text),
        Command::Resize { cols, rows, .. } => terminal.resize(*cols, *rows),
        Command::Scroll {
            lines, col, row, ..
        } => terminal.wheel(*lines, (*col, *row)),
        Command::Click { col, row, down, .. } => terminal.click((*col, *row), *down),
        Command::Drag { col, row, .. } => terminal.drag((*col, *row)),
        Command::Select {
            col,
            row,
            kind,
            from,
            ..
        } => {
            crate::grid::select(terminal, (*col, *row), *kind, *from);
            Ok(())
        }
        _ => Ok(()),
    };
}

/// The session's live terminal, or Groove's bash in place of one that ended.
fn login(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    session: SessionId,
    size: (u16, u16),
) -> u64 {
    if let Some(shell) = state
        .shell
        .shell(&session)
        .filter(|_| state.shell.live(&session))
    {
        return shell.id;
    }
    let made = start::groove_bash(state, size);
    open(state, services, spawner, session, made)
}

/// `text` typed into the session's terminal, opened when it has none live.
fn typed(
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
    (session, text): (SessionId, String),
    size: (u16, u16),
) {
    let id = login(state, services, spawner, session.clone(), size);
    state.shell.type_in(&session, id, text);
}

/// The session's terminal ended, when the session goes.
pub fn end(state: &mut AppState, session: &SessionId) {
    ended(state.shell.end(session));
}

fn ended(shell: Option<groove_shell_service::Shell>) {
    if let Some(terminal) = shell.and_then(|one| one.terminal) {
        let _ = terminal.terminate();
    }
}
