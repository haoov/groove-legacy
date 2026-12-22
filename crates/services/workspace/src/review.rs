//! The change the one cluster write waiting on the user would make, in a slot of its own.

use groove_types::ApprovalId;

use crate::{Prepared, Source, State};

impl State {
    /// The change of `id` held in its slot until it is decided.
    pub fn review(&mut self, id: &ApprovalId, change: Prepared) {
        self.stand(Source::Write(id.clone()), change);
    }

    /// The write whose change is held, when one is.
    pub fn reviewed(&self) -> Option<&str> {
        match &self.write.as_ref()?.source {
            Source::Write(id) => Some(id.as_str()),
            Source::Drift { .. } => None,
        }
    }

    /// The change of `id` let go; false when another write's, or none, is held.
    pub fn decided(&mut self, id: &ApprovalId) -> bool {
        let held = self.reviewed() == Some(id.as_str());
        if held {
            self.write = None;
        }
        held
    }
}
