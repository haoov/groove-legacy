//! A session's plan, and the review its agent drafted.

use groove_types::{Error, Plan, ReviewDraft, SessionId, WorktreeId};

use super::Service;

impl Service {
    pub async fn write_plan(&self, id: &SessionId, plan: &Plan) -> Result<(), Error> {
        Ok(self.store.write_plan(id, plan).await?)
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
