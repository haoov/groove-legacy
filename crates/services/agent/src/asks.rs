//! The cluster writes the agents wait on, on the queue and on their rows.

use groove_types::{Approval, ApprovalId, Ask, AttentionClass, SessionActivity, SessionId};

use crate::{NewAsk, Reply, State};

impl State {
    /// One write on the queue.
    pub fn asked(&mut self, new: NewAsk, reply: Reply) -> Approval {
        self.asks.queue(new, reply)
    }

    /// An approval already named, on the queue.
    pub fn queue_named(&mut self, approval: Approval, reply: Reply) {
        self.asks.hold(approval, reply);
    }

    /// The writes that session waits on, oldest first, as the rail and the review band say them.
    pub fn asks(&self, session: &SessionId) -> Vec<Ask> {
        self.asks.asks(session, ask_of)
    }

    /// The session's attention: a write it waits on first, then its agent's status.
    pub fn class(&self, session: &SessionId) -> AttentionClass {
        let asks = self.asks.waiting(session).next().is_some();
        match self.activity(session) {
            Some(activity) => activity.class(asks),
            None if asks => AttentionClass::NeedsYou,
            None => AttentionClass::Quiet,
        }
    }

    /// The cluster write that session waits on, which it answers before anything else.
    pub fn reviewed(&self, session: &SessionId) -> Option<&Approval> {
        self.asks
            .waiting(session)
            .find(|one| groove_tools::reviewed(&one.op))
    }

    /// The write one id names, taken off the queue.
    pub fn resolved(&mut self, id: &ApprovalId) -> Option<(Approval, Reply)> {
        self.asks.resolve(id)
    }

    /// Every write of a session, taken off the queue for the caller to refuse.
    pub fn forget_asks(&mut self, session: &SessionId) -> Vec<(Approval, Reply)> {
        self.asks.forget(session)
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
    }
}
