//! An MR: the worst run of its CI, and where its reviewers stand.

use crate::CiState;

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
