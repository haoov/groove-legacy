//! What happened on an MR beside its threads: pushes, reviews asked and given, state changes.

use crate::{ReviewState, Timestamp};

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct MrEvent {
    pub at: Timestamp,
    pub who: String,
    pub what: Happened,
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Happened {
    Pushed(Vec<Pushed>),
    /// The branch brought the commits of this one, as a rebase or a merge does.
    Rebased(String),
    Reviewed(ReviewState),
    ReviewAsked(Vec<String>),
    /// Any other event, in the forge's own words: `marked as ready`, `merged`.
    Said(String),
}

/// One commit a push brought, as its short sha and its subject.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Pushed {
    pub sha: String,
    pub subject: String,
}

/// The events with each run of pushes by one author made one push, at its first.
pub fn grouped(events: Vec<MrEvent>) -> Vec<MrEvent> {
    let mut out: Vec<MrEvent> = Vec::new();
    for one in events {
        let joined = match (out.last_mut(), &one.what) {
            (Some(last), Happened::Pushed(more)) if last.who == one.who => match &mut last.what {
                Happened::Pushed(commits) => {
                    commits.extend(more.iter().cloned());
                    true
                }
                _ => false,
            },
            _ => false,
        };
        if !joined {
            out.push(one);
        }
    }
    out
}
