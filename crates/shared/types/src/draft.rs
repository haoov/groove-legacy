//! The review an agent drafts on someone else's MR, which the user edits, then posts as one.

use crate::{ReviewVerdict, Timestamp};

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct ReviewDraft {
    pub verdict: ReviewVerdict,
    /// What the review says as a whole, beside its verdict.
    pub says: String,
    pub findings: Vec<Finding>,
    pub written_at: Timestamp,
}

/// One problem the review names, on the line it is about.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Finding {
    pub path: String,
    pub line: u32,
    pub body: String,
}
