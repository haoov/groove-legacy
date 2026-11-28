//! GitHub's timeline read as events: pushes, reviews asked and given, state changes.

use groove_types::{Happened, MrEvent, Pushed, ReviewState, grouped};

use super::reviews::nodes;
use super::{at, text};

/// Every event the timeline holds, oldest first.
pub(super) fn all(pr: &serde_json::Value) -> Vec<MrEvent> {
    let events = nodes(&pr["timelineItems"])
        .iter()
        .filter_map(event)
        .collect();
    grouped(events)
}

fn event(item: &serde_json::Value) -> Option<MrEvent> {
    let actor = text(&item["actor"]["login"]);
    let when = |field: &str| at(&item[field]).unwrap_or_default();
    let said = |word: &str| {
        Some((
            when("createdAt"),
            actor.clone(),
            Happened::Said(word.into()),
        ))
    };
    let (at, who, what) = match item["__typename"].as_str()? {
        "PullRequestCommit" => pushed(&item["commit"])?,
        "PullRequestReview" => {
            let state = reviewed(item["state"].as_str()?)?;
            (
                when("submittedAt"),
                text(&item["author"]["login"]),
                Happened::Reviewed(state),
            )
        }
        "ReviewRequestedEvent" => {
            let asked = &item["requestedReviewer"];
            let name = text(&asked["login"]);
            let name = if name.is_empty() {
                text(&asked["name"])
            } else {
                name
            };
            (
                when("createdAt"),
                actor.clone(),
                Happened::ReviewAsked(vec![name]),
            )
        }
        "ReadyForReviewEvent" => said("marked as ready")?,
        "ConvertToDraftEvent" => said("marked as draft")?,
        "HeadRefForcePushedEvent" => said("force-pushed")?,
        "MergedEvent" => said("merged")?,
        "ClosedEvent" => said("closed")?,
        "ReopenedEvent" => said("reopened")?,
        _ => return None,
    };
    Some(MrEvent { at, who, what })
}

/// One commit, by whoever GitHub matched it to, else the name it carries.
fn pushed(commit: &serde_json::Value) -> Option<(groove_types::Timestamp, String, Happened)> {
    let login = text(&commit["author"]["user"]["login"]);
    let who = if login.is_empty() {
        text(&commit["author"]["name"])
    } else {
        login
    };
    let one = Pushed {
        sha: text(&commit["abbreviatedOid"]),
        subject: text(&commit["messageHeadline"]),
    };
    let when = at(&commit["committedDate"]).unwrap_or_default();
    Some((when, who, Happened::Pushed(vec![one])))
}

/// A verdict; a review that only commented stands in the threads already.
fn reviewed(state: &str) -> Option<ReviewState> {
    match state {
        "APPROVED" => Some(ReviewState::Approved),
        "CHANGES_REQUESTED" => Some(ReviewState::ChangesRequested),
        _ => None,
    }
}
