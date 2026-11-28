//! An activity item's head: its mark's colour, who did what, on what.

use groove_types::{Happened, MrThread, ReviewState};
use groove_ui_kit::base::style::Role;

use super::Item;

/// Its head: the mark's colour, who, what in plain words or in Markdown, on what, whether done.
pub(super) struct Head {
    pub role: Role,
    pub who: String,
    pub verb: String,
    pub target: Option<String>,
    pub dim: bool,
    /// The thread and the note, where the user wrote the first one.
    pub own: Option<(String, String)>,
    pub thread: bool,
}

pub(super) fn head(item: &Item) -> Head {
    let one = match item {
        Item::Thread(one) => return threaded(one),
        Item::Event(one) => one,
    };
    let (role, verb, target) = match &one.what {
        Happened::Pushed(commits) if commits.len() == 1 => {
            (Role::Working, "pushed 1 commit".to_string(), None)
        }
        Happened::Pushed(commits) => (
            Role::Working,
            format!("pushed {} commits", commits.len()),
            None,
        ),
        Happened::Rebased(onto) => (Role::Working, "rebased on".into(), Some(onto.clone())),
        Happened::Reviewed(ReviewState::Approved) => (Role::Ok, "approved".into(), None),
        Happened::Reviewed(ReviewState::ChangesRequested) => {
            (Role::Bad, "requested changes".into(), None)
        }
        Happened::Reviewed(_) => (Role::Muted, "reviewed".into(), None),
        Happened::ReviewAsked(names) => (
            Role::Faint,
            "asked a review from".into(),
            Some(names.join(", ")),
        ),
        Happened::Said(words) => (Role::Faint, words.clone(), None),
    };
    Head {
        role,
        who: one.who.clone(),
        verb,
        target,
        dim: false,
        own: None,
        thread: false,
    }
}

fn threaded(one: &MrThread) -> Head {
    let first = one.notes.first();
    let at = first.and_then(|note| note.position.as_ref());
    let target = at.and_then(|at| {
        let path = at.new_path.clone().or_else(|| at.old_path.clone())?;
        let line = at.new_line.or(at.old_line);
        Some(line.map_or(path.clone(), |line| format!("{path}:{line}")))
    });
    let verb = match target {
        Some(_) => "commented on",
        None => "commented",
    };
    let dim = resolved(one);
    Head {
        role: if dim { Role::Ghost } else { Role::Attention },
        who: first.map(|note| note.author.clone()).unwrap_or_default(),
        verb: verb.to_string(),
        target,
        dim,
        own: first
            .filter(|note| note.mine)
            .map(|note| (one.id.clone(), note.id.clone())),
        thread: true,
    }
}

pub(super) fn resolved(thread: &MrThread) -> bool {
    thread.notes.first().is_some_and(|one| one.resolved)
}
