//! What a row does: on Enter or a click, and from each line of its menu.

use groove_controllers::{AppState, Command, delivery, session, task};
use groove_types::ReviewMr;

use super::rows::Item;

/// One thing a row does: its words in a menu, what it sends, and whether the panel stays.
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    pub label: &'static str,
    pub commands: Vec<Command>,
    pub keep: bool,
}

fn offered(label: &'static str, command: Command, keep: bool) -> Offered {
    Offered {
        label,
        commands: vec![command],
        keep,
    }
}

/// What Enter or a click does: open the row and switch to it; in the `background`, open it beside
/// the selection and keep the panel.
pub fn went(item: Item<'_>, background: bool) -> Offered {
    let command = match item {
        Item::Live(living) => {
            let session = living.session.id.clone();
            match background {
                true => Command::Session(session::Command::OpenBeside { session }),
                false => Command::Session(session::Command::Open { session }),
            }
        }
        Item::Next(one, _) => started(one.short_id.clone(), background),
        Item::Review(mr) => {
            let (project, iid) = (mr.project.clone(), mr.iid);
            match background {
                true => Command::Session(session::Command::ReviewBeside { project, iid }),
                false => Command::Session(session::Command::OpenReview { project, iid }),
            }
        }
    };
    offered("Open", command, background)
}

/// The lines of a row's menu, in order.
pub fn menu(app: &AppState, item: Item<'_>) -> Vec<Offered> {
    match item {
        Item::Live(living) => {
            let id = living.session.id.clone();
            let open = session::Command::Open {
                session: id.clone(),
            };
            let mut out = vec![offered("Open", Command::Session(open), false)];
            let task = living
                .session
                .task()
                .and_then(|one| app.task.by_external(one));
            if let Some(url) = task.and_then(|one| one.url.clone()) {
                let browse = Command::Task(task::Command::Browse { url });
                out.push(offered("Open the task on its source", browse, true));
            }
            let away = session::Command::DeleteLocal { session: id };
            out.push(offered("Delete locally", Command::Session(away), true));
            out
        }
        Item::Next(one, _) => {
            let short_id = one.short_id.clone();
            let mut out = vec![offered("Start the task", started(short_id, true), true)];
            if let Some(url) = one.url.clone() {
                let browse = Command::Task(task::Command::Browse { url });
                out.push(offered("Open in the browser", browse, true));
            }
            out
        }
        Item::Review(mr) => reviewing(app, mr),
    }
}

/// A review's menu: open, co-review beside, add to the selected session, open on the forge.
fn reviewing(app: &AppState, mr: &ReviewMr) -> Vec<Offered> {
    let (project, iid) = (mr.project.clone(), mr.iid);
    let open = session::Command::OpenReview {
        project: project.clone(),
        iid,
    };
    let co = session::Command::CoReview {
        project: project.clone(),
        iid,
    };
    let url = mr.web_url.clone();
    let forge = Command::Delivery(delivery::Command::BrowseMr { url });
    let mut out = vec![
        offered("Open the review", Command::Session(open), false),
        offered("Co-review in the background", Command::Session(co), true),
    ];
    let elsewhere = app.session.selected().map(|one| one.session.id.as_str());
    if elsewhere.is_some_and(|id| id != mr.session_id()) {
        let join = session::Command::JoinReview { project, iid };
        out.push(offered(
            "Add to this session",
            Command::Session(join),
            false,
        ));
    }
    out.push(offered("Open on the forge", forge, true));
    out
}

fn started(short_id: String, beside: bool) -> Command {
    Command::Task(task::Command::Start { short_id, beside })
}
