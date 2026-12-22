use crate::{ApprovalId, SessionId};

/// A queued write: `op` names the controller, `payload` its arguments.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Approval {
    pub id: ApprovalId,
    pub session: SessionId,
    pub op: String,
    pub payload: serde_json::Value,
}
