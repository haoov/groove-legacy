//! A reply being typed under a thread of the MR, and what its words become.

use groove_controllers::delivery::{self, ThreadAct};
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
}

impl PartialEq for Noting {
    fn eq(&self, other: &Self) -> bool {
        let held = |one: &Self| (one.buffer.text(), one.buffer.selections().to_vec());
        let whose = (&self.anchor, &self.thread, &self.editing);
        whose == (&other.anchor, &other.thread, &other.editing) && held(self) == held(other)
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
        }
    }

    /// An empty row under a thread of the MR tab's activity.
    pub fn under(thread: String) -> Self {
        Self {
            anchor: None,
            buffer: Buffer::default(),
            thread,
            editing: None,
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
        }
    }

    /// What the reply says, with nothing around it.
    pub fn said(&self) -> String {
        self.buffer.text().trim().to_string()
    }

    /// The reply sent under its thread, or nothing while it says nothing.
    pub fn sent(&self) -> Option<delivery::Command> {
        let body = self.said();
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
