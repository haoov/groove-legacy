//! An Argo CD Application's drift, in a slot of its own.

use crate::{Prepared, Source, State};

/// The Application, by its hub context, namespace and name.
pub type DriftKey = (String, String, String);

/// The drift read out, and the last read that failed with what it said, each by Application and version.
#[derive(Debug, Default)]
pub struct DriftRead {
    pub asking: Option<(DriftKey, String)>,
    pub failed: Option<(DriftKey, String, String)>,
}

impl State {
    /// The Application whose drift is held, and the version it was read at.
    pub fn drift(&self) -> Option<(&DriftKey, &str)> {
        match &self.drift.as_ref()?.source {
            Source::Drift { app, at } => Some((app, at)),
            Source::Write(_) => None,
        }
    }

    /// The drift of `app` at `at` held in its slot.
    pub fn drifted(&mut self, (app, at): (DriftKey, String), prepared: Prepared) {
        self.stand(Source::Drift { app, at }, prepared);
    }

    /// The drift let go; false when none was held.
    pub fn undrift(&mut self) -> bool {
        self.drift.take().is_some()
    }
}
