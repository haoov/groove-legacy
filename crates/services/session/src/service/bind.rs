//! A task bound to an explorer in place: its explorer branches renamed for the task, put back on failure.

use groove_sessions::Moved;
use groove_types::{Error, Session, Task, Worktree};

use super::Service;

impl Service {
    /// The explorer `session` bound to `task`, and its worktrees as they stand now.
    pub async fn bind(
        &self,
        session: &Session,
        worktrees: &[Worktree],
        task: &Task,
    ) -> Result<(Session, Vec<Worktree>), Error> {
        let bound = Session {
            title: task.title.clone(),
            task: Some(task.external_id.clone()),
            ..session.clone()
        };
        let relocated = (self.pool)
            .relocate(&session.id, &bound, worktrees, task.tag())
            .await?;
        let moved: Vec<Moved> = relocated
            .moves()
            .map(|(worktree, branch, path)| Moved {
                worktree: worktree.clone(),
                branch: branch.to_string(),
                path,
            })
            .collect();
        if let Err(e) = self.store.bind(&session.id, task, &moved).await {
            relocated.put_back().await;
            return Err(e.into());
        }
        let worktrees = relocated.landed(&bound);
        Ok((bound, worktrees))
    }
}
