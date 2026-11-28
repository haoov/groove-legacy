//! What a row says of its session: a tag of capitals, and the number its title leads with.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{Forge, TaskKey};

use crate::about::{About, about};

/// `TSK`, `EXP`, `MR` or `PR`.
pub(crate) fn tag(app: &AppState, open: &Open) -> &'static str {
    match about(app, open) {
        About::Task => "TSK",
        About::Explorer => "EXP",
        About::Review(read) => match forge(open, read.map(|(forge, _)| forge)) {
            Forge::Github => "PR",
            Forge::Gitlab => "MR",
        },
    }
}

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

/// The forge a review stands on: the MR's word for it, else its repo's host.
fn forge(open: &Open, read: Option<Forge>) -> Forge {
    read.unwrap_or_else(|| {
        open.repos
            .first()
            .map_or(Forge::Gitlab, |repo| Forge::of_host(&repo.host))
    })
}
