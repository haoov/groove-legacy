//! The review drafts on a session's worktrees, one a worktree.

use groove_types::{Finding, ReviewDraft, ReviewVerdict, SessionId, Timestamp, WorktreeId};

use crate::{Result, Store};

impl Store {
    /// The draft written over the one before on that worktree.
    pub async fn write_draft(
        &self,
        (session, worktree): (&SessionId, &WorktreeId),
        draft: &ReviewDraft,
    ) -> Result<()> {
        let findings = serde_json::to_string(&draft.findings).unwrap_or_else(|_| "[]".into());
        let verdict = serde_json::to_value(draft.verdict).unwrap_or_default();
        sqlx::query(
            "INSERT INTO review_drafts
                (worktree_id, session_id, verdict, says, findings, written_at)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT(worktree_id) DO UPDATE SET
                verdict = excluded.verdict, says = excluded.says,
                findings = excluded.findings, written_at = excluded.written_at",
        )
        .bind(worktree.as_str())
        .bind(session.as_str())
        .bind(verdict.as_str().unwrap_or("comment"))
        .bind(&draft.says)
        .bind(findings)
        .bind(draft.written_at.seconds())
        .execute(self.db.pool())
        .await?;
        Ok(())
    }

    /// The draft gone, once posted or dropped.
    pub async fn drop_draft(&self, worktree: &WorktreeId) -> Result<()> {
        sqlx::query("DELETE FROM review_drafts WHERE worktree_id = ?")
            .bind(worktree.as_str())
            .execute(self.db.pool())
            .await?;
        Ok(())
    }

    /// Every draft on the session's worktrees.
    pub async fn drafts_of(&self, session: &SessionId) -> Result<Vec<(WorktreeId, ReviewDraft)>> {
        let rows: Vec<DraftRow> = sqlx::query_as(
            "SELECT worktree_id, verdict, says, findings, written_at FROM review_drafts
             WHERE session_id = ?",
        )
        .bind(session.as_str())
        .fetch_all(self.db.pool())
        .await?;
        Ok(rows.into_iter().map(drafted).collect())
    }
}

type DraftRow = (String, String, String, String, i64);

fn drafted((worktree, verdict, says, findings, written_at): DraftRow) -> (WorktreeId, ReviewDraft) {
    let verdict = serde_json::from_value(serde_json::Value::String(verdict))
        .unwrap_or(ReviewVerdict::Comment);
    let findings: Vec<Finding> = serde_json::from_str(&findings).unwrap_or_default();
    let draft = ReviewDraft {
        verdict,
        says,
        findings,
        written_at: Timestamp::new(written_at),
    };
    (WorktreeId::new(worktree), draft)
}
