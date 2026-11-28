//! Where a session stands, as its own agent last summed it up.

use crate::Timestamp;

/// The agent's resume of its session: a summary, then what is done, what waits, what comes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resume {
    pub summary: String,
    pub done: Vec<String>,
    pub needs_you: Vec<String>,
    pub next: Vec<String>,
    pub written_at: Timestamp,
    /// The conversation's turns when it was written, when the conversation was read.
    pub turns: Option<u32>,
}

impl Resume {
    /// Each item on one line, its spaces collapsed; an empty one dropped.
    pub fn items(said: impl IntoIterator<Item = String>) -> Vec<String> {
        said.into_iter()
            .map(|one| one.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|one| !one.is_empty())
            .collect()
    }
}
