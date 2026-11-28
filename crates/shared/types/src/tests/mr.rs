//! An MR: the worst run of its CI, and where its reviewers stand.

use crate::{CiState, MrState, Timestamp};

#[test]
fn the_worst_check_of_a_run_is_the_one_it_reports() {
    use CiState::{Canceled, Failed, Pending, Running, Skipped, Success, Unknown};
    assert_eq!(Success.worst(Failed), Failed);
    assert_eq!(Failed.worst(Running), Failed);
    assert_eq!(Running.worst(Success), Running);
    assert_eq!(Pending.worst(Canceled), Pending, "the run is not done");
    assert_eq!(Skipped.worst(Success), Success, "a run that passed passed");
    assert_eq!(Unknown.worst(Success), Unknown);
}

fn details(reviewers: Vec<crate::Reviewer>) -> crate::MrDetails {
    crate::MrDetails {
        title: String::new(),
        mine: false,
        description: String::new(),
        author: "haoov".into(),
        source_branch: "one".into(),
        target_branch: "main".into(),
        state: MrState::Open,
        draft: false,
        created_at: Timestamp::new(0),
        updated_at: Timestamp::new(0),
        web_url: String::new(),
        approval: None,
        reviewers,
    }
}

#[test]
fn one_reviewer_asking_for_changes_is_enough() {
    use crate::ReviewState::{ChangesRequested, Requested};
    let reviewer = |name: &str, state| crate::Reviewer {
        name: name.into(),
        state,
    };
    let asked = details(vec![
        reviewer("one", Requested),
        reviewer("two", ChangesRequested),
    ]);
    assert!(asked.changes_requested());
    assert!(!details(vec![reviewer("one", Requested)]).changes_requested());
}
