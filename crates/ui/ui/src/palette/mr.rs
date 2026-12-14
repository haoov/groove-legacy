//! The MR's own commands on the selected worktree: none writes its text.

use groove_controllers::delivery::{Command as Mr, Say};
use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command};
use groove_types::{ReviewVerdict, Worktree};

use super::Entry;

pub(super) fn entries(app: &AppState, open: &Open, worktree: &Worktree) -> Vec<Entry> {
    let mr = |verb: &str, label: &str, one: Mr| {
        Entry::command(format!("mr {verb}"), label, Command::Delivery(one))
    };
    let delivery = app.delivery.row(&worktree.id, open.status_of(&worktree.id));
    let Some(held) = delivery.mr else {
        return Vec::new();
    };
    let mut out = vec![
        mr(
            "open",
            "Open the MR in the browser",
            Mr::BrowseMr { url: held.url },
        ),
        mr("refresh", "Read the MR again", Mr::RefreshMr),
    ];
    if app.delivery.foreign(worktree) {
        let approve = Mr::Say(Say::Review(ReviewVerdict::Approve));
        out.push(mr("approve", "Approve the MR", approve));
    }
    out.push(mr("close", "Close the MR", Mr::CloseMr));
    out
}
