//! What is asked before a write or a loss, in a popup in the middle of the window: the act and
//! what it acts on, what it sets, then its answers.

mod pane;

use groove_controllers::AppState;

use crate::Asking;
use crate::views::session::resources::{Write, Written};

pub(crate) use pane::draw;

/// The popup's words: the act, what it acts on and where, a line on what follows, the answer.
struct Words {
    act: &'static str,
    object: String,
    place: String,
    said: Option<String>,
    yes: String,
    bad: bool,
    sets: Option<Sets>,
}

/// What the popup sets before it is answered.
enum Sets {
    Count(u32),
    Prune(bool),
}

fn asked(app: &AppState, ask: &Asking) -> Words {
    let lost = |act, object: &str, said: &str, yes: &str| Words {
        act,
        object: object.to_string(),
        place: String::new(),
        said: Some(said.to_string()),
        yes: yes.to_string(),
        bad: true,
        sets: None,
    };
    match ask {
        Asking::Tab(path) => {
            let name = crate::views::name_of(path);
            lost("close", name, "Its unsaved edits are lost.", "Discard")
        }
        Asking::Path(path) => lost("delete", path, "Everything under it goes too.", "Delete"),
        Asking::Row(written) => row(app, written),
        Asking::TurnOff(source) => lost(
            "turn off",
            source.label(),
            "Its token and names go.",
            "Turn off",
        ),
        Asking::Unshare => {
            let url = app.config.shared().map_or("", |one| one.url.as_str());
            lost("stop sharing", url, "Its copy goes.", "Stop sharing")
        }
        Asking::DeleteSkill(id) => lost("delete", id, "Its file goes.", "Delete"),
    }
}

fn row(app: &AppState, written: &Written) -> Words {
    let link = &written.link;
    let place = match &link.namespace {
        Some(namespace) => format!("{} · {namespace}", link.context),
        None => link.context.clone(),
    };
    let asked = Words {
        act: written.write.act(),
        object: format!("{}/{}", link.kind.kind.to_lowercase(), link.name),
        place,
        said: None,
        yes: String::new(),
        bad: false,
        sets: None,
    };
    match written.write {
        Write::Scale(count) => Words {
            yes: format!("Scale to {count}"),
            sets: Some(Sets::Count(count)),
            ..asked
        },
        Write::Sync { prune } => Words {
            act: "sync",
            said: Some(counted(app, written)),
            yes: if prune { "Sync and prune" } else { "Sync" }.to_string(),
            bad: prune,
            sets: Some(Sets::Prune(prune)),
            ..asked
        },
        Write::Delete => Words {
            yes: "Delete".to_string(),
            bad: true,
            ..asked
        },
        Write::Restart => Words {
            yes: "Restart".to_string(),
            ..asked
        },
        Write::Refresh { .. } => Words {
            yes: "Refresh".to_string(),
            ..asked
        },
    }
}

/// `2 out of sync · 1 to prune`; one resource when a row of the Application asks.
fn counted(app: &AppState, written: &Written) -> String {
    if !written.resources.is_empty() {
        return format!("{} resource of the Application.", written.resources.len());
    }
    let part = written.link.read(app).and_then(|one| one.app.as_deref());
    let Some(part) = part else {
        return "The whole Application.".to_string();
    };
    let all = &part.resources;
    let drifted = all.iter().filter(|one| one.out_of_sync() && !one.prune);
    let gone = all.iter().filter(|one| one.prune).count();
    format!("{} out of sync · {gone} to prune", drifted.count())
}
