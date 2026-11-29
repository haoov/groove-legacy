//! The number a row gives its session.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::TaskKey;

use crate::about::{About, about};

/// `#148` for a GitHub issue or PR, `!88` for a GitLab MR, a Notion task's own id; none for
/// an explorer.
pub(crate) fn number(app: &AppState, open: &Open) -> Option<String> {
    if let Some(external_id) = open.session.task() {
        return match TaskKey::parse(external_id).ok()? {
            TaskKey::Github { number, .. } => Some(format!("#{number}")),
            TaskKey::Notion { .. } => app
                .task
                .by_external(external_id)
                .map(|task| task.short_id.clone()),
        };
    }
    match about(app, open) {
        About::Review(Some((forge, number))) => Some(format!("{}{number}", forge.sigil())),
        _ => None,
    }
}
