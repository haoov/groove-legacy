//! What a session is about: its bound task, someone else's MR it holds, or neither.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{Forge, Session};
use groove_ui_kit::base::mark::Mark;

pub(crate) enum About {
    Task,
    /// Someone else's MR: its forge and number once read or queued.
    Review(Option<(Forge, String)>),
    Explorer,
}

pub(crate) fn about(app: &AppState, open: &Open) -> About {
    if open.session.task.is_some() {
        return About::Task;
    }
    let foreign = open
        .worktrees
        .iter()
        .find(|one| app.delivery.foreign(&one.id));
    let held = foreign.and_then(|one| app.delivery.held(&one.id)?.mr.as_ref());
    if let Some(mr) = held {
        return About::Review(Some((mr.forge, mr.remote_id.clone())));
    }
    match (queued(app, &open.session), foreign) {
        (Some(review), _) => review,
        (None, Some(_)) => About::Review(None),
        (None, None) => About::Explorer,
    }
}

/// A session on the rail or off it: off it, only its task or the review queue tell.
pub(crate) fn of(app: &AppState, session: &Session) -> About {
    match app.session.get(&session.id) {
        Some(open) => about(app, open),
        None if session.task.is_some() => About::Task,
        None => queued(app, session).unwrap_or(About::Explorer),
    }
}

/// The review the queue asks of the user that this session was opened for.
fn queued(app: &AppState, session: &Session) -> Option<About> {
    let mut queued = app.delivery.reviews.iter();
    let mr = queued.find(|mr| mr.session_id() == session.id.as_str())?;
    Some(About::Review(Some((mr.forge, mr.iid.to_string()))))
}

impl About {
    pub(crate) fn mark(&self) -> Mark {
        match self {
            About::Task => Mark::Task,
            About::Review(_) => Mark::Review,
            About::Explorer => Mark::Explorer,
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        match self {
            About::Task => "task",
            About::Review(_) => "review",
            About::Explorer => "explorer",
        }
    }
}
