//! A task marked as maintenance.

use groove_types::{SessionId, Timestamp};

use crate::tests::fixture;
use crate::{AppState, Command, Services, SyncSpawner, dispatch, session};

const PARENT: &str = "MAINT-47";

pub(crate) struct Maintaining {
    pub _home: tempfile::TempDir,
    pub state: AppState,
    pub services: Services,
    pub spawner: SyncSpawner,
    pub parent: SessionId,
}

/// A task on the rail and in the store; marked when `marked`.
pub(crate) fn maintaining(marked: bool) -> Maintaining {
    let (home, spawner, services, mut state) = fixture::fresh();
    let task = groove_types::Task {
        external_id: groove_types::ExternalId::new(format!("notion:{PARENT}")),
        short_id: PARENT.into(),
        title: "Maintenance 2026 week 47".into(),
        status: "In progress".into(),
        intent: None,
        priority: None,
        dates: groove_types::TaskDates::default(),
        estimate: None,
        logged: None,
        synced_at: Timestamp::now(),
        provider: groove_types::ProviderId::Notion,
        url: None,
        project: None,
        branch_tag: None,
    };
    let now = Timestamp::now();
    let session = groove_session_service::task_session(&task, now);
    spawner
        .block_on(services.session.create_task(&session, &task, now))
        .expect("the task's session");
    let parent = session.id.clone();
    state.session.open(session, now);
    if marked {
        let mark = session::Command::SetMaintenance {
            session: parent.clone(),
            on: true,
        };
        dispatch(Command::Session(mark), &mut state, &services, &spawner);
    }
    Maintaining {
        _home: home,
        state,
        services,
        spawner,
        parent,
    }
}

#[test]
fn only_a_task_is_marked_as_maintenance() {
    let (_home, spawner, services, mut state) = fixture::with_explorer();
    let explorer = SessionId::new("explorer-1");
    let mark = session::Command::SetMaintenance {
        session: explorer.clone(),
        on: true,
    };
    dispatch(Command::Session(mark), &mut state, &services, &spawner);
    assert!(
        !state
            .session
            .get(&explorer)
            .expect("open")
            .state
            .maintenance
    );
    assert!(!state.errors.is_empty(), "the user hears why");
}
