//! What a session's agent last wrote of where it stands.

use groove_types::{Error, Resume, SessionId};

use super::Service;

impl Service {
    pub async fn write_resume(&self, id: &SessionId, resume: &Resume) -> Result<(), Error> {
        Ok(self.store.write_resume(id, resume).await?)
    }
}
