//! Each line's id, kept while the line stands, and its stamp, moved when its text or colours change.

use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// `count` numbers never given before.
fn fresh(count: usize) -> Range<u64> {
    let first = NEXT.fetch_add(count as u64, Ordering::Relaxed);
    first..first + count as u64
}

/// One id and one stamp per line of the rope, a trailing empty line included.
#[derive(Debug, Clone)]
pub(crate) struct Ids {
    ids: Vec<u64>,
    stamps: Vec<u64>,
}

impl Ids {
    pub(crate) fn new(lines: usize) -> Self {
        Self {
            ids: fresh(lines).collect(),
            stamps: fresh(lines).collect(),
        }
    }

    /// Line `line`'s id; none past the last.
    pub(crate) fn of(&self, line: usize) -> Option<u64> {
        self.ids.get(line).copied()
    }

    pub(crate) fn stamp(&self, line: usize) -> Option<u64> {
        self.stamps.get(line).copied()
    }

    /// The line whose id is `id`.
    pub(crate) fn find(&self, id: u64) -> Option<usize> {
        self.ids.iter().position(|one| *one == id)
    }

    /// Lines `line..line + gone` became `came` lines: those both hold keep their ids.
    pub(crate) fn replace(&mut self, line: usize, gone: usize, came: usize) {
        let end = line.saturating_add(gone).min(self.ids.len());
        let start = line.min(end);
        let held = (end - start).min(came);
        self.renew(start..start + held);
        let added = came - held;
        self.ids.splice(start + held..end, fresh(added));
        self.stamps.splice(start + held..end, fresh(added));
    }

    /// The lines in `lines` take new stamps.
    pub(crate) fn renew(&mut self, lines: Range<usize>) {
        let end = lines.end.min(self.stamps.len());
        let start = lines.start.min(end);
        let stamps = fresh(end - start);
        self.stamps[start..end]
            .iter_mut()
            .zip(stamps)
            .for_each(|(one, stamp)| *one = stamp);
    }
}

impl crate::Document {
    /// Line `at`'s id, kept while the line stands.
    pub fn line_id(&self, at: usize) -> Option<u64> {
        self.ids.of(at)
    }

    /// Line `at`'s stamp: a new one each time its text or its colours change.
    pub fn line_stamp(&self, at: usize) -> Option<u64> {
        self.ids.stamp(at)
    }

    /// The line whose id is `id`.
    pub fn line_of(&self, id: u64) -> Option<usize> {
        self.ids.find(id)
    }

    /// New stamps for the lines whose colours `old`'s tree no longer gives.
    pub(crate) fn recolour(&mut self, old: Option<&crate::highlight::Syntax>) {
        let changed = match (old, self.syntax.as_ref()) {
            (Some(old), Some(new)) => old.changed(new),
            (None, None) => Some(Vec::new()),
            _ => None,
        };
        let Some(changed) = changed else {
            self.ids.renew(0..self.text.len_lines());
            return;
        };
        let last = self.text.len_bytes();
        for bytes in changed {
            let first = bytes.start.min(last);
            let end = bytes.end.min(last).max(first);
            let start = self.text.byte_to_line(first);
            let end = self.text.byte_to_line(end.saturating_sub(1).max(first));
            self.ids.renew(start..end + 1);
        }
    }
}
