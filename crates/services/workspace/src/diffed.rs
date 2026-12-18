//! One change as rows: its files, their rows, both sides coloured, and the rows last drawn.

use std::collections::BTreeMap;
use std::ops::Range;

use groove_types::{FileDiff, RowKind};

use crate::{Changes, Painted, State};

/// Which change a surface draws.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Slot {
    /// The worktree's change, or the commit's it shows.
    #[default]
    Worktree,
    /// An Application's drift read from Argo CD.
    Drift,
    /// The cluster write waiting on the user.
    Write,
}

#[derive(Debug, Default)]
pub struct Diffed {
    pub files: Vec<FileDiff>,
    /// Every changed file's rows, the whole change as one surface.
    pub changes: Changes,
    /// Both sides parsed, for the files whose rows are on screen.
    pub coloured: BTreeMap<String, Painted>,
    /// The rows the surface last drew.
    pub showing: Range<usize>,
}

impl Diffed {
    /// The paths whose rows `rows` covers.
    pub fn over(&self, rows: Range<usize>) -> Vec<String> {
        let mut paths: Vec<String> = Vec::new();
        for row in rows {
            let Some((file, _)) = self.changes.at(row) else {
                break;
            };
            let path = &file.path;
            if paths.last() != Some(path) {
                paths.push(path.clone());
            }
        }
        paths
    }

    /// The file a gap row belongs to, and the old-side lines it hides.
    pub(crate) fn gap_at(&self, row: usize) -> Option<(String, Range<u32>)> {
        let (file, at) = self.changes.at(row)?;
        let RowKind::Gap(lines) = file.row(at)?.kind else {
            return None;
        };
        let start = (0..at)
            .rev()
            .find_map(|one| file.row(one)?.old)
            .map(|old| old + 1)
            .unwrap_or_default();
        Some((file.path.clone(), start..start + lines))
    }
}

impl State {
    /// The change `slot` holds; an empty one when it holds none.
    pub fn diff(&self, slot: Slot) -> &Diffed {
        let held = match slot {
            Slot::Worktree => return &self.own,
            Slot::Drift => self.drift.as_ref(),
            Slot::Write => self.write.as_ref(),
        };
        held.map_or(&self.none, |one| &one.diffed)
    }

    pub fn diff_mut(&mut self, slot: Slot) -> Option<&mut Diffed> {
        match slot {
            Slot::Worktree => Some(&mut self.own),
            Slot::Drift => self.drift.as_mut().map(|one| &mut one.diffed),
            Slot::Write => self.write.as_mut().map(|one| &mut one.diffed),
        }
    }

    /// Only `path` of `slot`'s change takes rows, or none with none.
    pub fn focus_in(&mut self, slot: Slot, path: Option<String>) {
        if let Some(diffed) = self.diff_mut(slot) {
            diffed.changes.focus(path);
        }
    }
}
