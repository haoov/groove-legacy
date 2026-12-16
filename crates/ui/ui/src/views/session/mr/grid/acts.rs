//! The keys a row's owner answers: a thread's, a commit's, the review draft's.

use groove_types::MrThread;

use super::Owner;
use crate::hit::Target;
use crate::views::grid::{Span, rule};
use crate::views::session::Drafted;
use crate::views::session::mr::MrAct;

/// One key: the character, its word, what it asks.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Act {
    pub key: char,
    pub word: &'static str,
    pub act: MrAct,
}

const fn act(key: char, word: &'static str, act: MrAct) -> Act {
    Act { key, word, act }
}

/// What the keys do on a row of `owner`.
pub(crate) fn acts(owner: Owner) -> Vec<Act> {
    match owner {
        Owner::Thread(thread, note) => {
            let mut out = offered(thread);
            out.extend(owned(thread, note));
            out
        }
        Owner::Says => vec![act('e', "edit", MrAct::Redraft(Drafted::Says))],
        Owner::Finding(at, one) => vec![
            act('o', "show", MrAct::ShowAt(one.path.clone(), one.line)),
            act('e', "edit", MrAct::Redraft(Drafted::Finding(at))),
            act('d', "drop", MrAct::DropFinding(at)),
        ],
        Owner::Review(Some(_)) => vec![
            act('p', "post the review", MrAct::Post),
            act('a', "review again", MrAct::Review),
        ],
        Owner::Review(None) => vec![act('a', "ask the agent to review", MrAct::Review)],
        Owner::Nothing | Owner::Section | Owner::Commit(_) => Vec::new(),
    }
}

/// `o show` where it stands on a line, `r reply` and `x resolve` where it resolves.
fn offered(thread: &MrThread) -> Vec<Act> {
    let Some(first) = thread.notes.first() else {
        return Vec::new();
    };
    let id = || thread.id.clone();
    let mut out = Vec::new();
    if first.position.is_some() {
        out.push(act('o', "show", MrAct::Show(id())));
    }
    if first.resolvable {
        out.push(act('r', "reply", MrAct::Reply(id())));
        out.push(match first.resolved {
            true => act('x', "reopen", MrAct::Resolve(id(), false)),
            false => act('x', "resolve", MrAct::Resolve(id(), true)),
        });
    }
    out
}

/// `e edit` and `d delete` on the user's own note.
pub(crate) fn owned(thread: &MrThread, note: usize) -> Vec<Act> {
    let Some(one) = thread.notes.get(note).filter(|one| one.mine) else {
        return Vec::new();
    };
    vec![
        act('e', "edit", MrAct::Edit(thread.id.clone(), one.id.clone())),
        act('d', "delete", MrAct::Delete(one.id.clone())),
    ]
}

/// What the keys press on a row of `owner`.
pub(super) fn keyed(owner: Owner) -> Vec<(char, Target)> {
    let acts = acts(owner).into_iter();
    acts.map(|one| (one.key, Target::MrAct(one.act))).collect()
}

/// What `enter` presses on a row of `owner`: a commit's change, a thread's or a finding's line.
pub(super) fn entered(owner: Owner) -> Option<Target> {
    match owner {
        Owner::Commit(sha) => Some(Target::Commit(sha.to_string())),
        Owner::Thread(..) | Owner::Finding(..) => {
            let show = acts(owner).into_iter().find(|one| one.key == 'o')?;
            Some(Target::MrAct(show.act))
        }
        _ => None,
    }
}

/// `acts` as key chips.
pub(super) fn shown<'a>(acts: Vec<Act>) -> Vec<Span<'a>> {
    rule::keys(
        acts.into_iter()
            .map(|one| (one.key, one.word, Target::MrAct(one.act))),
    )
}
