use crate::{ApprovalId, Timestamp};

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum AgentStatus {
    Idle,
    Working,
    /// Waiting on the user: a question, or a permission the terminal asks for.
    Asking,
    Done {
        seen: bool,
    },
    Exited {
        code: i32,
    },
    Error {
        message: String,
    },
}

/// A write waiting on the user, shown on the session's row.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Ask {
    pub id: ApprovalId,
    pub op: String,
    pub subject: String,
    /// The whole of what it writes.
    #[serde(default)]
    pub text: String,
}

/// The `agent` service's slice for one open session.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct SessionActivity {
    pub status: AgentStatus,
    pub changed_at: Timestamp,
    pub seen_at: Option<Timestamp>,
}

/// Colour and motion follow the class, nothing else.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttentionClass {
    NeedsYou,
    ActWhenYouLook,
    Moving,
    Quiet,
}

impl SessionActivity {
    /// The class its status falls in; a write it waits on raises it to `NeedsYou`.
    pub fn class(&self, asks: bool) -> AttentionClass {
        if asks {
            return AttentionClass::NeedsYou;
        }
        match self.status {
            AgentStatus::Exited { .. } | AgentStatus::Error { .. } | AgentStatus::Asking => {
                AttentionClass::NeedsYou
            }
            AgentStatus::Done { seen: false } => AttentionClass::ActWhenYouLook,
            AgentStatus::Working => AttentionClass::Moving,
            AgentStatus::Idle | AgentStatus::Done { seen: true } => AttentionClass::Quiet,
        }
    }
}
