//! The activity's rows: its rule, then each item kept, in time order, down a `│` gutter.

use std::collections::HashSet;

use groove_controllers::delivery_service::Snapshot;
use groove_types::{Happened, MrEvent, MrThread};
use groove_ui_kit::base::style::Role;

use super::section::{Section, ruled};
use super::{Block, INSET, MARK, Out, Owner, WORDS, head, lead};
use crate::Ui;
use crate::views::grid::{Span, key_of};
use crate::views::session::mr::activity::{self, Item};

/// Where a reply's words start: past its `└ `.
const REPLIED: usize = WORDS + MARK * 2;

/// The rule, then each item the filter keeps while the section is open.
pub(super) fn blocks<'a>(out: &mut Vec<Block<'a>>, read: &'a Snapshot, ui: &Ui) {
    let all = activity::items(read);
    let waiting = all.iter().filter(|one| activity::open(one)).count();
    let open = crate::views::session::cards::shown(ui, super::super::ACTIVITY);
    let shown = ui.session.activity;
    let fix = read.details.mine && waiting > 0;
    let rule = Section::Activity(open, shown, waiting, fix);
    let kept: Vec<Item> = match open {
        true => all
            .into_iter()
            .filter(|one| activity::kept(one, shown))
            .collect(),
        false => Vec::new(),
    };
    out.push(Block::Activity(rule, open && kept.is_empty()));
    let last = kept.len().saturating_sub(1);
    let mut taken = HashSet::new();
    for (at, one) in kept.into_iter().enumerate() {
        let mut key = match one {
            Item::Thread(thread) => key_of(("thread", &thread.id)),
            Item::Event(event) => key_of((event.at, &event.who)),
        };
        while !taken.insert(key) {
            key = key_of(key);
        }
        out.push(Block::Item(one, at == last, key));
    }
}

pub(super) fn rule<'a>(out: &mut Out<'a, '_>, rule: Section<'a>, empty: bool) {
    let row = ruled(out, rule);
    out.push(row);
    if empty {
        out.words("Nothing yet.", (Role::Faint, INSET), Owner::Section);
    }
}

pub(super) fn item<'a>(out: &mut Out<'a, '_>, item: &Item<'a>, last: bool) {
    let said = head::head(activity::head::head(item), activity::at(item));
    match *item {
        Item::Thread(thread) => {
            out.put(said, Owner::Thread(thread, 0));
            threaded(out, thread);
        }
        Item::Event(event) => {
            let owner = match &event.what {
                Happened::Pushed(commits) => commits.first().map(|one| one.sha.as_str()),
                _ => None,
            };
            out.put(said, owner.map_or(Owner::Nothing, Owner::Commit));
            pushed(out, event);
        }
    }
    if !last {
        out.blank(true);
    }
}

fn pushed<'a>(out: &mut Out<'a, '_>, event: &'a MrEvent) {
    let Happened::Pushed(commits) = &event.what else {
        return;
    };
    for one in commits {
        out.item(("commit", &one.sha));
        out.put(
            head::commit(&one.sha, &one.subject),
            Owner::Commit(&one.sha),
        );
    }
}

/// Its first note, its replies on `└`, then its keys or the reply being typed.
fn threaded<'a>(out: &mut Out<'a, '_>, thread: &'a MrThread) {
    let draft = out.seen.noting.filter(|one| one.thread == thread.id);
    let edited = |note: &str| draft.is_some_and(|one| one.editing.as_deref() == Some(note));
    let role = match activity::resolved(thread) {
        true => Role::Ghost,
        false => Role::Muted,
    };
    for (at, note) in thread.notes.iter().enumerate() {
        out.item(("note", &note.id));
        let owner = Owner::Thread(thread, at);
        if at > 0 {
            let mut fold = lead(true);
            fold.to(WORDS).push(Span::sign("┊", Role::Ghost));
            out.put(fold, owner);
            out.put(head::replied(note, owner), owner);
        }
        let inset = if at == 0 { WORDS } else { REPLIED };
        match (draft, edited(&note.id)) {
            (Some(noting), true) => out.typing(noting, inset, owner),
            _ => out.prose(&note.body, (role, inset), owner),
        }
    }
    let owner = Owner::Thread(thread, 0);
    out.item("keys");
    if activity::resolved(thread) {
        out.words("resolved", (Role::Ghost, WORDS), owner);
    }
    match draft {
        Some(noting) if noting.editing.is_none() => out.typing(noting, WORDS, owner),
        Some(_) => {}
        None if !super::acts(owner).is_empty() => out.keys(owner, true),
        None => {}
    }
}
