//! A reply being typed under a thread of the MR, and what its words become.

use groove_controllers::delivery::{self, DraftAct, ThreadAct};
use groove_controllers::workspace_service::Buffer;
use groove_types::Anchor;

/// A reply being typed: the lines its thread hangs on in the surface, if any, the thread, its words.
#[derive(Debug, Clone)]
pub struct Noting {
    pub anchor: Option<Anchor>,
    pub buffer: Buffer,
    pub thread: String,
    /// The user's own note written again, in place of a new reply.
    pub editing: Option<String>,
    /// A part of the review draft written again, in place of a note.
    pub drafted: Option<Drafted>,
}

/// The part of the review draft a box writes again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drafted {
    Says,
    Finding(usize),
}

impl PartialEq for Noting {
    fn eq(&self, other: &Self) -> bool {
        let held = |one: &Self| (one.buffer.text(), one.buffer.selections().to_vec());
        let whose = (&self.anchor, &self.thread, &self.editing, self.drafted);
        let theirs = (&other.anchor, &other.thread, &other.editing, other.drafted);
        whose == theirs && held(self) == held(other)
    }
}

impl Eq for Noting {}

impl Noting {
    /// An empty row under a thread, for the words that answer it.
    pub fn reply(anchor: Anchor, thread: String) -> Self {
        Self {
            anchor: Some(anchor),
            buffer: Buffer::default(),
            thread,
            editing: None,
            drafted: None,
        }
    }

    /// An empty row under a thread of the MR tab's activity.
    pub fn under(thread: String) -> Self {
        Self {
            anchor: None,
            buffer: Buffer::default(),
            thread,
            editing: None,
            drafted: None,
        }
    }

    /// A part of the review draft, its words ready to be written again.
    pub fn drafting(part: Drafted, said: &str) -> Self {
        let mut buffer = Buffer::default();
        buffer.edit(&groove_types::Edit::Insert(said.to_string()));
        Self {
            anchor: None,
            buffer,
            thread: String::new(),
            editing: None,
            drafted: Some(part),
        }
    }

    /// The user's own note `note` of `thread`, its words ready to be written again.
    pub fn edit(thread: String, note: String, body: &str) -> Self {
        let mut buffer = Buffer::default();
        buffer.edit(&groove_types::Edit::Insert(body.to_string()));
        Self {
            anchor: None,
            buffer,
            thread,
            editing: Some(note),
            drafted: None,
        }
    }

    /// What the reply says, with nothing around it.
    pub fn said(&self) -> String {
        self.buffer.text().trim().to_string()
    }

    /// The reply sent under its thread, or nothing while it says nothing.
    pub fn sent(&self) -> Option<delivery::Command> {
        let body = self.said();
        if let Some(part) = self.drafted {
            let act = match part {
                Drafted::Says => DraftAct::Says(body),
                Drafted::Finding(_) if body.is_empty() => return None,
                Drafted::Finding(at) => DraftAct::Finding(at, body),
            };
            return Some(delivery::Command::Draft(act));
        }
        if body.is_empty() {
            return None;
        }
        let act = match self.editing.clone() {
            Some(note) => ThreadAct::Edit { note, body },
            None => ThreadAct::Reply {
                thread: self.thread.clone(),
                body,
            },
        };
        Some(delivery::Command::Thread(act))
    }
}
