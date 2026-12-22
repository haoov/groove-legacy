//! The transcript as blocks: what each draws, and the turns they open.

use groove_types::Timestamp;
use groove_types::chat::{Chat, Edit, Entry};

/// A block the transcript draws: an entry with when it was said, a run of edits, or a message
/// waiting for the agent's turn; `from` the index of its first entry or message.
#[derive(Clone, Copy)]
pub(crate) enum Row<'a> {
    /// `head` when it opens a turn.
    Entry {
        entry: &'a Entry,
        at: Option<Timestamp>,
        head: bool,
        from: usize,
    },
    Edits {
        edits: &'a [Entry],
        head: bool,
        from: usize,
    },
    Queued {
        text: &'a str,
        head: bool,
        from: usize,
    },
}

/// Who speaks in a turn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    You,
    Agent,
}

/// Who an entry speaks for; none for a rule that ends a turn.
fn side(entry: &Entry) -> Option<Side> {
    match entry {
        Entry::You(_) => Some(Side::You),
        Entry::Interrupted | Entry::Failed(_) => None,
        _ => Some(Side::Agent),
    }
}

/// Whether the entry at `at` opens a turn: its side differs from the entry before.
fn opens(entries: &[Entry], at: usize) -> bool {
    let now = side(&entries[at]);
    let before = at.checked_sub(1).and_then(|one| side(&entries[one]));
    now.is_some() && now != before
}

impl Row<'_> {
    pub(crate) fn head(&self) -> bool {
        match *self {
            Row::Entry { head, .. } | Row::Edits { head, .. } | Row::Queued { head, .. } => head,
        }
    }
}

/// The transcript as blocks, oldest first: edits back to back as one.
pub(crate) fn blocks(chat: Option<&Chat>) -> Vec<Row<'_>> {
    let Some(chat) = chat else {
        return Vec::new();
    };
    let entries = chat.entries();
    let mut out = Vec::with_capacity(entries.len());
    let mut at = 0;
    while at < entries.len() {
        let head = opens(entries, at);
        let count = entries[at..]
            .iter()
            .take_while(|one| matches!(one, Entry::Edit(_)))
            .count();
        if count > 0 {
            let edits = &entries[at..at + count];
            out.push(Row::Edits {
                edits,
                head,
                from: at,
            });
            at += count;
            continue;
        }
        let stamp = chat.stamp(at);
        let entry = &entries[at];
        out.push(Row::Entry {
            entry,
            at: stamp,
            head,
            from: at,
        });
        at += 1;
    }
    out
}

/// The files a run of edits wrote.
pub(crate) fn written(edits: &[Entry]) -> impl Iterator<Item = &Edit> {
    edits.iter().filter_map(|one| match one {
        Entry::Edit(edit) => Some(edit),
        _ => None,
    })
}
