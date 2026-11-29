//! What a session's agent last wrote of where it stands.

use groove_types::{Error, Resume, ReviewDraft, SessionId, WorktreeId};

use super::Service;

impl Service {
    pub async fn write_resume(&self, id: &SessionId, resume: &Resume) -> Result<(), Error> {
        Ok(self.store.write_resume(id, resume).await?)
    }

    pub async fn write_draft(
        &self,
        at: (&SessionId, &WorktreeId),
        draft: &ReviewDraft,
    ) -> Result<(), Error> {
        Ok(self.store.write_draft(at, draft).await?)
    }

    pub async fn drop_draft(&self, worktree: &WorktreeId) -> Result<(), Error> {
        Ok(self.store.drop_draft(worktree).await?)
    }
}
