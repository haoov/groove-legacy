//! A task's Start, filled from its first session when the source gives none.

use groove_types::{ExternalId, ProviderId, Task, TaskDates, Timestamp};

const DAY: i64 = 86_400;

fn external() -> ExternalId {
    ExternalId::new("github.com/haoov/groove#50")
}

fn task() -> Task {
    Task {
        external_id: external(),
        short_id: "gh-haoov-groove-50".into(),
        title: "Harden Groove".into(),
        status: "In progress".into(),
        intent: None,
        priority: None,
        dates: TaskDates::default(),
        estimate: None,
        logged: None,
        synced_at: Timestamp::now(),
        provider: ProviderId::Github,
        url: None,
        project: None,
        branch_tag: None,
    }
}

#[test]
fn a_task_the_source_gives_no_start_starts_with_its_first_session() {
    let mut state = crate::State {
        tasks: vec![task()].into(),
        ..Default::default()
    };
    let days = [5, 3, 9].map(|at| (external(), Timestamp::new(at * DAY).day()));
    state.started(days);
    assert_eq!(
        state.tasks[0].dates.start,
        Some(Timestamp::new(3 * DAY).day())
    );
}
