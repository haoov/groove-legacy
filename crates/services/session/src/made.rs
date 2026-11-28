//! A new session of each kind, as it is first written down.

use groove_types::{Session, SessionId, Task, Timestamp};

/// The session that works a task: its short id is the session's own.
pub fn task_session(task: &Task, now: Timestamp) -> Session {
    Session {
        id: SessionId::new(task.short_id.clone()),
        title: task.title.clone(),
        task: Some(task.external_id.clone()),
        created_at: now,
    }
}

/// The explorer that reviews an MR: the same id every time, its title.
pub fn review_session(mr: &groove_types::ReviewMr, now: Timestamp) -> Session {
    Session {
        id: SessionId::new(mr.session_id()),
        title: mr.title.clone(),
        task: None,
        created_at: now,
    }
}

/// An explorer: no ticket yet, a title the user gave or the default.
pub fn explorer(title: Option<&str>, now: Timestamp) -> Session {
    let short = uuid::Uuid::new_v4().simple().to_string();
    let title = title
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or("Explorer")
        .to_string();
    Session {
        id: SessionId::new(format!("explorer-{}", &short[..8])),
        title,
        task: None,
        created_at: now,
    }
}
