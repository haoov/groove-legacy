//! What Groove types into a terminal for the user, and the cluster each terminal points at.

use groove_types::SessionId;

use crate::State;

impl State {
    /// The terminal a proposed line goes to: the one the selected tab gives the keys.
    pub fn last(&self, session: &SessionId) -> Option<u64> {
        self.shells(session)?.focused()
    }

    /// `text` typed into the terminal `id` once it waits on a line.
    pub fn type_in(&mut self, session: &SessionId, id: u64, text: String) {
        if let Some(shell) = self.shell_mut(session, id) {
            shell.queued = Some(text);
        }
        self.flush(session, id);
    }

    /// The line waiting for the terminal `id`, typed now that its shell waits on one.
    pub fn flush(&mut self, session: &SessionId, id: u64) {
        let Some(shell) = self.shell_mut(session, id) else {
            return;
        };
        let Some(terminal) = shell.terminal.as_ref() else {
            return;
        };
        if terminal.prompt_from().is_none() || shell.queued.is_none() {
            return;
        }
        if let Some(text) = shell.queued.take() {
            let _ = terminal.write(text.as_bytes());
        }
    }

    /// The terminal's `KUBECONFIG` when its cluster was not read from that one yet.
    pub fn unnamed(&self, session: &SessionId, id: u64) -> Option<String> {
        let shell = self.shells(session)?.get(id)?;
        let now = shell.terminal.as_ref()?.kubeconfig()?;
        (shell.kubeconfig.as_ref() != Some(&now)).then_some(now)
    }

    /// The cluster read from `kubeconfig` for the terminal `id`.
    pub fn named(
        &mut self,
        session: &SessionId,
        id: u64,
        (kubeconfig, context): (String, Option<String>),
    ) {
        if let Some(shell) = self.shell_mut(session, id) {
            (shell.kubeconfig, shell.context) = (Some(kubeconfig), context);
        }
    }
}
