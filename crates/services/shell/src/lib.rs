//! The shell capability. Each session's own terminal, opened in its directory.

mod closing;
#[cfg(test)]
mod tests;
mod typed;

use std::path::{Path, PathBuf};

use groove_types::{Error, Revision, SessionId, ThemeName};

pub use groove_terminal::{AnsiPalette, Hooks, PtySpec, Rc, Run, Select, Shape, Terminal, bash};

/// One terminal of a session; `terminal` is `None` while it starts, or when it failed.
#[derive(Debug)]
pub struct Shell {
    pub id: u64,
    pub terminal: Option<Terminal>,
    pub failed: Option<String>,
    pub exited: Option<u32>,
    /// The cluster its `KUBECONFIG` points at, `context/namespace`.
    pub context: Option<String>,
    /// The `KUBECONFIG` the cluster was read from, and the commands ended by then.
    pub kubeconfig: Option<(String, u64)>,
    /// A line Groove types at its next prompt.
    pub queued: Option<String>,
}

/// The `shell` slice of `AppState`: each session's one terminal.
#[derive(Debug, Default)]
pub struct State {
    sessions: Vec<(SessionId, Shell)>,
    next: u64,
    revision: Revision,
}

impl State {
    pub fn shell(&self, session: &SessionId) -> Option<&Shell> {
        let held = self.sessions.iter().find(|(id, _)| id == session);
        held.map(|(_, one)| one)
    }

    /// Moves each time a shell is added, changed or taken out.
    pub fn revision(&self) -> u64 {
        self.revision.get()
    }

    fn shell_mut(&mut self, session: &SessionId, id: u64) -> Option<&mut Shell> {
        self.revision = Revision::next();
        let held = self.sessions.iter_mut().find(|(one, _)| one == session);
        held.map(|(_, one)| one).filter(|one| one.id == id)
    }

    /// The id of the session's terminal.
    pub fn held(&self, session: &SessionId) -> Option<u64> {
        self.shell(session).map(|one| one.id)
    }

    pub fn terminal(&self, session: &SessionId, id: u64) -> Option<&Terminal> {
        let shell = self.shell(session).filter(|one| one.id == id)?;
        shell.terminal.as_ref()
    }

    /// Whether the session's terminal starts or runs: held, not failed, not exited.
    pub fn live(&self, session: &SessionId) -> bool {
        let shell = self.shell(session);
        shell.is_some_and(|one| one.failed.is_none() && one.exited.is_none())
    }

    /// Every running terminal of every session in these colours.
    pub fn recolor(&self, palette: AnsiPalette) {
        let running = self
            .sessions
            .iter()
            .filter_map(|(_, one)| one.terminal.as_ref());
        running.for_each(|one| one.recolor(palette));
    }

    /// A new terminal's place while it starts, and the one it replaces for the caller to end.
    pub fn reserve(&mut self, session: &SessionId) -> (u64, Option<Shell>) {
        self.next += 1;
        let shell = Shell {
            id: self.next,
            terminal: None,
            failed: None,
            exited: None,
            context: None,
            kubeconfig: None,
            queued: None,
        };
        let gone = self.end(session);
        self.sessions.push((session.clone(), shell));
        self.revision = Revision::next();
        (self.next, gone)
    }

    /// What the spawn gave; a place closed while it started ends the terminal it got.
    pub fn started(&mut self, session: &SessionId, id: u64, result: Result<Terminal, Error>) {
        let Some(shell) = self.shell_mut(session, id) else {
            if let Ok(orphan) = result {
                let _ = orphan.terminate();
            }
            return;
        };
        match result {
            Ok(terminal) => shell.terminal = Some(terminal),
            Err(e) => shell.failed = Some(e.message),
        }
        self.flush(session, id);
    }
}

/// What the reader threads tell this capability.
#[derive(Debug)]
pub enum Event {
    Damaged {
        session: SessionId,
        id: u64,
    },
    Exited {
        session: SessionId,
        id: u64,
        code: u32,
    },
}

pub fn apply(state: &mut State, event: Event) {
    match event {
        Event::Damaged { .. } => {}
        Event::Exited { session, id, code } => {
            if let Some(shell) = state.shell_mut(&session, id) {
                shell.exited = Some(code);
            }
        }
    }
}

/// The login shell `program` in `cwd`, on a grid of `cols` by `rows`; `sh` when none is named.
/// `home` is the one it reads its profile from.
pub fn spec(program: &str, (cwd, home): (PathBuf, &Path), (cols, rows): (u16, u16)) -> PtySpec {
    let program = match program.is_empty() {
        true => "/bin/sh".to_string(),
        false => program.to_string(),
    };
    PtySpec {
        program,
        args: vec!["-l".to_string()],
        cwd,
        env: vec![
            ("TERM".to_string(), "xterm-256color".to_string()),
            ("HOME".to_string(), home.to_string_lossy().into_owned()),
        ],
        rows,
        cols,
    }
}

pub async fn spawn(spec: PtySpec, palette: AnsiPalette, hooks: Hooks) -> Result<Terminal, Error> {
    Terminal::spawn(spec, palette, hooks)
        .await
        .map_err(|e| Error::new(groove_types::ErrorKind::Io, e.to_string()))
}

/// The terminal colours that go with the theme.
pub fn palette(theme: ThemeName) -> AnsiPalette {
    match theme {
        ThemeName::Latte => AnsiPalette::LATTE,
        ThemeName::Frappe => AnsiPalette::FRAPPE,
        ThemeName::Macchiato => AnsiPalette::MACCHIATO,
        ThemeName::Mocha => AnsiPalette::MOCHA,
        ThemeName::Defense => AnsiPalette::DEFENSE,
        ThemeName::DefenseLight => AnsiPalette::DEFENSE_LIGHT,
    }
}
