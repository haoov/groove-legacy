//! A maintenance task: the flag, and the session opened for each of its alerts.

use groove_types::{AlertSession, Error, Session, SessionId, Timestamp};

use super::Service;

impl Service {
    pub async fn set_maintenance(&self, id: &SessionId, on: bool) -> Result<(), Error> {
        Ok(self.store.set_maintenance(id, on).await?)
    }

    /// Inserts the explorer, remembers the alert it was opened for, puts it on the rail.
    pub async fn create_for_alert(
        &self,
        session: &Session,
        alert: &AlertSession,
        now: Timestamp,
    ) -> Result<(), Error> {
        self.store.create_explorer(session).await?;
        self.store.remember_alert(alert).await?;
        self.on_rail(&session.id, now).await
    }
}
