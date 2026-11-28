//! A task bound to an explorer: its row takes the task, its worktrees their new branches.

use groove_types::{SessionId, Task, WorktreeId};

use crate::{Error, Result, Store};

/// Where one worktree went: its new branch and its new path.
pub struct Moved {
    pub worktree: WorktreeId,
    pub branch: String,
    pub path: String,
}

impl Store {
    /// The explorer bound to `task` and titled after it, its moved worktrees written, in one transaction.
    pub async fn bind(&self, id: &SessionId, task: &Task, moved: &[Moved]) -> Result<()> {
        self.remember(task).await?;
        let mut tx = self.db.pool().begin().await?;
        let done = sqlx::query(
            "UPDATE sessions SET kind = 'task', external_id = ?, title = ?
             WHERE id = ? AND kind = 'explorer'",
        )
        .bind(task.external_id.as_str())
        .bind(&task.title)
        .bind(id.as_str())
        .execute(&mut *tx)
        .await?;
        if done.rows_affected() == 0 {
            return Err(wrong("explorer", id));
        }
        for one in moved {
            sqlx::query("UPDATE worktrees SET branch = ?, path = ? WHERE id = ?")
                .bind(&one.branch)
                .bind(&one.path)
                .bind(one.worktree.as_str())
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
}

/// The refusal of a session that is not of the kind a write needs.
pub(crate) fn wrong(expected: &'static str, id: &SessionId) -> Error {
    Error::WrongKind {
        expected,
        id: id.clone(),
    }
}
