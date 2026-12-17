//! The MR's activity in time order: its threads and its events, and what the chips keep of them.

use groove_controllers::delivery_service::Snapshot;
use groove_types::{Happened, MrEvent, MrThread, Timestamp};

pub(crate) mod head;

pub(crate) use head::resolved;

/// What the activity shows: all of it, its threads, or its pushes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shown {
    #[default]
    All,
    Threads,
    Commits,
}

/// The filter's tabs, left to right.
pub(crate) const SHOWN: [Shown; 3] = [Shown::All, Shown::Threads, Shown::Commits];

#[derive(Clone, Copy)]
pub(crate) enum Item<'a> {
    Thread(&'a MrThread),
    Event(&'a MrEvent),
}

/// Every thread and event, oldest first.
pub(crate) fn items(read: &Snapshot) -> Vec<Item<'_>> {
    let threads = read.threads.iter().map(Item::Thread);
    let mut out: Vec<Item> = threads.chain(read.events.iter().map(Item::Event)).collect();
    out.sort_by_key(at);
    out
}

/// Whether `shown` keeps the item.
pub(crate) fn kept(item: &Item, shown: Shown) -> bool {
    match (shown, item) {
        (Shown::All, _) | (Shown::Threads, Item::Thread(_)) => true,
        (Shown::Commits, Item::Event(one)) => {
            matches!(one.what, Happened::Pushed(_) | Happened::Rebased(_))
        }
        _ => false,
    }
}

/// Whether a thread still waits on someone.
pub(crate) fn open(item: &Item) -> bool {
    matches!(item, Item::Thread(one) if !resolved(one) && resolvable(one))
}

fn resolvable(thread: &MrThread) -> bool {
    thread.notes.first().is_some_and(|one| one.resolvable)
}

pub(crate) fn at(item: &Item) -> Timestamp {
    match item {
        Item::Thread(one) => one.notes.first().map(|n| n.created_at).unwrap_or_default(),
        Item::Event(one) => one.at,
    }
}
