//! A change apart from the worktree's: an Argo CD Application's drift, or a cluster write under review.

use std::collections::BTreeMap;

use groove_diff::{Changes, Document};
use groove_types::ApprovalId;

use crate::{Diffed, DriftKey, Painted, State};

/// What the change standing in comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// An Application's drift, read at its resourceVersion.
    Drift { app: DriftKey, at: String },
    /// The cluster write waiting on the user.
    Write(ApprovalId),
}

impl Source {
    /// The same Application, or the same write, whatever its version.
    fn same(&self, other: &Source) -> bool {
        match (self, other) {
            (Source::Drift { app, .. }, Source::Drift { app: other, .. }) => app == other,
            (Source::Write(one), Source::Write(other)) => one == other,
            _ => false,
        }
    }
}

/// A drift or a write's change, in its own slot.
#[derive(Debug)]
pub struct StandIn {
    pub source: Source,
    pub diffed: Diffed,
}

impl StandIn {
    /// Nothing differs: an Application in sync.
    pub fn empty(&self) -> bool {
        self.diffed.files.is_empty()
    }
}

/// A change made ready off the main thread: the stream, each file's counts, and both sides coloured.
#[derive(Debug)]
pub struct Prepared {
    files: Vec<groove_types::FileDiff>,
    changes: Changes,
    coloured: BTreeMap<String, Painted>,
}

/// Every file's rows and colours from its two sides; slow on a large Application.
pub fn prepare(pairs: Vec<(String, String, String)>) -> Prepared {
    let coloured = pairs
        .iter()
        .map(|(path, old, new)| {
            let sides = Painted {
                old: Document::new(path, old),
                new: Document::new(path, new),
            };
            (path.clone(), sides)
        })
        .collect();
    let (files, changes) = groove_diff::from_pairs(pairs);
    Prepared {
        files,
        changes,
        coloured,
    }
}

/// `prepare` run on a thread of its own.
pub async fn prepared(pairs: Vec<(String, String, String)>) -> groove_types::Result<Prepared> {
    groove_sync::blocking(move || Ok(prepare(pairs))).await
}

impl State {
    /// `prepared` held in its source's slot, its focus kept for the same source, else its first file focused.
    pub(crate) fn stand(&mut self, source: Source, prepared: Prepared) {
        self.moved();
        let held = match source {
            Source::Drift { .. } => &mut self.drift,
            Source::Write(_) => &mut self.write,
        };
        let same = held.as_ref().filter(|one| one.source.same(&source));
        let kept = same.and_then(|one| one.diffed.changes.focused().map(str::to_string));
        let showing = same.map_or(0..0, |one| one.diffed.showing.clone());
        let mut diffed = Diffed {
            files: prepared.files,
            changes: prepared.changes,
            coloured: prepared.coloured,
            showing,
        };
        let kept = kept.filter(|one| diffed.changes.get(one).is_some());
        let first = diffed.changes.files().first().map(|one| one.path.clone());
        diffed.changes.focus(kept.or(first));
        *held = Some(StandIn { source, diffed });
    }
}
