//! Groove's own bash of a session, apart from its tabs: the commands typed at the prompt run in it.

use groove_types::{Prompt, SessionId};

use crate::{Shell, State};

/// Groove's bash: the cwd and the kubeconfig it last reported, and the line they make.
#[derive(Debug)]
pub struct Bound {
    pub id: u64,
    pub shell: Shell,
    /// The lines typed while it starts, written once it runs.
    queued: Vec<String>,
    reported: Option<Reported>,
    pub line: Option<Prompt>,
}

/// What the shell last said: its folder and its kubeconfig.
pub type Reported = (Option<String>, Option<String>);

impl State {
    pub fn bound(&self, session: &SessionId) -> Option<&Bound> {
        self.shells(session)?.bound.as_ref()
    }

    /// Whether the session's bash runs, or is starting.
    pub fn live(&self, session: &SessionId) -> bool {
        let Some(bound) = self.bound(session) else {
            return false;
        };
        bound.shell.exited.is_none() && bound.shell.failed.is_none()
    }

    /// A place for the session's bash while it starts; the one it replaces, for the caller to end.
    pub fn bind(&mut self, session: &SessionId) -> (u64, Option<Shell>) {
        self.next += 1;
        let id = self.next;
        let shell = Shell {
            id,
            terminal: None,
            failed: None,
            exited: None,
        };
        let bound = Bound {
            id,
            shell,
            queued: Vec::new(),
            reported: None,
            line: None,
        };
        let shells = self.shells_mut(session);
        let gone = shells.bound.replace(bound);
        (id, gone.map(|one| one.shell))
    }

    /// A line for the session's bash: written when it runs, kept while it starts. False when
    /// it has no bash, or its bash ended.
    pub fn run(&mut self, session: &SessionId, line: &str) -> bool {
        if !self.live(session) {
            return false;
        }
        let shell = self.bound(session).map(|one| &one.shell);
        if let Some(terminal) = shell.and_then(|one| one.terminal.as_ref()) {
            let _ = terminal.write(format!("{line}\r").as_bytes());
            return true;
        }
        let shells = self.held_mut(session);
        let bound = shells.and_then(|one| one.bound.as_mut());
        bound
            .into_iter()
            .for_each(|one| one.queued.push(line.into()));
        true
    }

    /// The lines typed while the bash started, written to it.
    pub(crate) fn flush(&mut self, session: &SessionId, id: u64) {
        let Some(shells) = self.held_mut(session) else {
            return;
        };
        let Some(bound) = shells.bound.as_mut().filter(|one| one.id == id) else {
            return;
        };
        let queued = std::mem::take(&mut bound.queued);
        if let Some(terminal) = &bound.shell.terminal {
            for line in queued {
                let _ = terminal.write(format!("{line}\r").as_bytes());
            }
        }
    }

    /// What the bash reports now, when it differs from what its line was made from.
    pub fn moved(&mut self, session: &SessionId) -> Option<Reported> {
        let bound = self.held_mut(session)?.bound.as_mut()?;
        let terminal = bound.shell.terminal.as_ref()?;
        let now = (terminal.cwd(), terminal.kubeconfig());
        if bound.reported.as_ref() == Some(&now) {
            return None;
        }
        bound.reported = Some(now.clone());
        Some(now)
    }

    /// The line made from what the bash reported.
    pub fn lined(&mut self, session: &SessionId, line: Prompt) {
        let held = self.held_mut(session).and_then(|one| one.bound.as_mut());
        if let Some(bound) = held {
            bound.line = Some(line);
        }
    }
}
