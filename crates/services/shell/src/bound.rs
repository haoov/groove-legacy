//! Groove's own bash of a session: the commands typed at the prompt run in it.

use groove_types::{Prompt, SessionId};

use crate::{Shell, State, Tab};

/// The tab Groove's bash stands in.
pub const NAME: &str = "groove";

/// Where Groove's bash stands: the cwd and the kubeconfig it last reported, and the line they make.
#[derive(Debug, Default)]
pub struct Bound {
    pub id: u64,
    /// The lines typed while it starts, written once it runs.
    queued: Vec<String>,
    reported: Option<Reported>,
    pub line: Option<Prompt>,
}

/// What the shell last said: its folder and its kubeconfig.
pub type Reported = (Option<String>, Option<String>);

impl State {
    /// The session's bash, when it still stands among its terminals.
    pub fn bound(&self, session: &SessionId) -> Option<&Bound> {
        let shells = self.shells(session)?;
        let bound = shells.bound.as_ref()?;
        shells.get(bound.id).map(|_| bound)
    }

    /// Whether the session's bash runs, or is starting.
    pub fn live(&self, session: &SessionId) -> bool {
        let Some(bound) = self.bound(session) else {
            return false;
        };
        let shell = self.shells(session).and_then(|one| one.get(bound.id));
        shell.is_some_and(|one| one.exited.is_none() && one.failed.is_none())
    }

    /// A place for the session's bash, in a tab of its own; the tab shown stays shown.
    pub fn bind(&mut self, session: &SessionId) -> u64 {
        self.next += 2;
        let (id, tab) = (self.next - 1, self.next);
        let shells = self.shells_mut(session);
        shells.tabs.push(Tab {
            id: tab,
            name: Some(NAME.into()),
            panes: vec![Shell {
                id,
                terminal: None,
                failed: None,
                exited: None,
            }],
            focused: id,
        });
        shells.selected = shells.selected.or(Some(tab));
        shells.bound = Some(Bound {
            id,
            ..Bound::default()
        });
        id
    }

    /// A line for the session's bash: written when it runs, kept while it starts. False when
    /// it has no bash, or its bash ended.
    pub fn run(&mut self, session: &SessionId, line: &str) -> bool {
        if !self.live(session) {
            return false;
        }
        let id = self.bound(session).map(|one| one.id).unwrap_or_default();
        let shell = self.shells(session).and_then(|one| one.get(id));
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
        if let Some(terminal) = shells.get(id).and_then(|one| one.terminal.as_ref()) {
            for line in queued {
                let _ = terminal.write(format!("{line}\r").as_bytes());
            }
        }
    }

    /// What the bash reports now, when it differs from what its line was made from.
    pub fn moved(&mut self, session: &SessionId) -> Option<Reported> {
        let shells = self.held_mut(session)?;
        let id = shells.bound.as_ref()?.id;
        let terminal = shells.get(id)?.terminal.as_ref()?;
        let now = (terminal.cwd(), terminal.kubeconfig());
        let bound = shells.bound.as_mut()?;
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
