//! Who has reviewed the MR, and who it is still waiting on.

use groove_types::{MrApproval, ReviewState, Reviewer};

use super::text;

/// Every reviewer: the verdicts given, then the people still asked for one.
pub(super) fn all(pr: &serde_json::Value) -> Vec<Reviewer> {
    let mut out = given(pr);
    for name in requested(pr) {
        if !out.iter().any(|one| one.name == name) {
            out.push(Reviewer {
                name,
                state: ReviewState::Requested,
            });
        }
    }
    out
}

/// What the MR's approval stands at, and whether the viewer gave it.
pub(super) fn approval(pr: &serde_json::Value, me: &str) -> MrApproval {
    let approved_by: Vec<String> = given(pr)
        .into_iter()
        .filter(|one| one.state == ReviewState::Approved)
        .map(|one| one.name)
        .collect();
    MrApproval {
        approved: approved(pr),
        approved_by_me: approved_by.iter().any(|name| name == me),
        approved_by,
    }
}

/// Approved as the repo's rules decide; where it requires no review, once anyone approved.
pub(super) fn approved(pr: &serde_json::Value) -> bool {
    match pr["reviewDecision"].as_str() {
        Some(decision) => decision == "APPROVED",
        None => given(pr)
            .iter()
            .any(|one| one.state == ReviewState::Approved),
    }
}

/// The latest verdict of each reviewer who gave one.
fn given(pr: &serde_json::Value) -> Vec<Reviewer> {
    nodes(&pr["latestReviews"])
        .iter()
        .filter_map(|review| {
            Some(Reviewer {
                name: login(&review["author"])?,
                state: verdict(review["state"].as_str()?)?,
            })
        })
        .collect()
}

/// Whether a review is still asked of `me`, whatever they said before.
pub(super) fn asks(pr: &serde_json::Value, me: &str) -> bool {
    requested(pr).iter().any(|name| name == me)
}

/// Everyone a review is still asked of.
fn requested(pr: &serde_json::Value) -> Vec<String> {
    nodes(&pr["reviewRequests"])
        .iter()
        .filter_map(|request| login(&request["requestedReviewer"]))
        .collect()
}

/// GitHub's word for a verdict. One that only commented gave no verdict.
fn verdict(state: &str) -> Option<ReviewState> {
    match state {
        "APPROVED" => Some(ReviewState::Approved),
        "CHANGES_REQUESTED" => Some(ReviewState::ChangesRequested),
        "COMMENTED" => Some(ReviewState::Commented),
        _ => None,
    }
}

fn login(who: &serde_json::Value) -> Option<String> {
    let name = text(&who["login"]);
    (!name.is_empty()).then_some(name)
}

pub(super) use groove_types::json::nodes;
