//! The poll's clock and tick, and whose MR a worktree holds.

use groove_types::WorktreeId;

use crate::State;

/// When the poll ticks, how often it reads everything, and how old a read may grow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clock {
    pub now: groove_types::Timestamp,
    pub every: i64,
    pub stale_after: i64,
}

impl State {
    /// One tick of the poll: old reads aged, the worktrees to read now, the pass marked when it ran.
    pub fn tick(
        &mut self,
        focused: bool,
        (shown, living): (&[WorktreeId], &[WorktreeId]),
        clock: Clock,
    ) -> Vec<WorktreeId> {
        self.aged_out(clock.now, clock.stale_after);
        let wanted = self.wanted(focused, shown, living, (clock.now, clock.every));
        if !wanted.is_empty() && self.poll.due(clock.now, clock.every) {
            self.poll.ran(clock.now);
        }
        wanted
    }

    /// Whether the worktree holds an MR someone else opened.
    pub fn foreign(&self, worktree: &groove_types::Worktree) -> bool {
        let read = self.held(&worktree.id).and_then(|held| held.read.as_ref());
        if let Some(read) = read {
            return !read.details.mine;
        }
        let asked = |mr: &&groove_types::ReviewMr| {
            mr.source_branch == worktree.branch
                && mr.slug().as_deref() == Some(worktree.repo.as_str())
        };
        self.reviews.iter().any(|mr| asked(&mr))
    }
}
