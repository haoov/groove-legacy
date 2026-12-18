//! A session's terminal taken out; the caller ends it.

use groove_types::SessionId;

use crate::{Shell, State};

impl State {
    /// Takes the terminal `id` out while it is still the session's.
    pub fn close(&mut self, session: &SessionId, id: u64) -> Option<Shell> {
        let held = self.shell(session).is_some_and(|one| one.id == id);
        held.then(|| self.end(session)).flatten()
    }

    pub fn end(&mut self, session: &SessionId) -> Option<Shell> {
        let at = self.sessions.iter().position(|(id, _)| id == session)?;
        self.revision = groove_types::Revision::next();
        Some(self.sessions.remove(at).1)
    }
}
