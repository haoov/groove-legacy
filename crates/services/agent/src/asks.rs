//! The cluster writes the agents wait on, on the queue and on their rows.

use groove_types::{Approval, ApprovalId, SessionActivity, SessionId};

use crate::{NewAsk, Reply, State};

impl State {
    /// One write on the queue, and on the row that asks for it.
    pub fn asked(&mut self, new: NewAsk, reply: Reply) -> Approval {
        let session = new.session.clone();
        let approval = self.asks.queue(new, reply);
        self.told(&session);
        approval
    }

    /// The cluster write that session waits on, which it answers before anything else.
    pub fn reviewed(&self, session: &SessionId) -> Option<&Approval> {
        self.asks
            .waiting(session)
            .find(|one| groove_tools::reviewed(&one.op))
    }

    /// The write one id names, taken off the queue and off the row.
    pub fn resolved(&mut self, id: &ApprovalId) -> Option<(Approval, Reply)> {
        let taken = self.asks.resolve(id)?;
        let session = taken.0.session.clone();
        self.told(&session);
        Some(taken)
    }

    /// Every write of a session, taken off the queue for the caller to refuse.
    pub fn forget_asks(&mut self, session: &SessionId) -> Vec<(Approval, Reply)> {
        let dropped = self.asks.forget(session);
        self.told(session);
        dropped
    }

    /// The row says what the queue holds.
    fn told(&mut self, session: &SessionId) {
        let asks = self.asks.asks(session, ask_of);
        if let Some(activity) = self.activity_mut(session) {
            activity.asks = asks;
        }
    }

    pub(crate) fn activity_mut(&mut self, session: &SessionId) -> Option<&mut SessionActivity> {
        self.agents
            .iter_mut()
            .find(|(id, _)| id == session)
            .map(|(_, a)| &mut a.activity)
    }
}

/// A queued write as the rail and the review band say it.
fn ask_of(one: &groove_types::Approval) -> groove_types::Ask {
    groove_types::Ask {
        id: one.id.clone(),
        op: one.op.clone(),
        subject: groove_tools::subject(&one.op, &one.payload),
        text: groove_tools::said(&one.op, &one.payload),
        worktree: groove_tools::acts_in(&one.payload).map(groove_types::WorktreeId::new),
    }
}
