//! Each line's id: a new one whenever its text or its colours change, unique in the process.

use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(1);

/// `count` ids never given before.
fn fresh(count: usize) -> Range<u64> {
    let first = NEXT.fetch_add(count as u64, Ordering::Relaxed);
    first..first + count as u64
}

/// One id per line of the rope, a trailing empty line included.
#[derive(Debug, Clone)]
pub(crate) struct Ids(Vec<u64>);

impl Ids {
    pub(crate) fn new(lines: usize) -> Self {
        Self(fresh(lines).collect())
    }

    /// Line `line`'s id; none past the last.
    pub(crate) fn of(&self, line: usize) -> Option<u64> {
        self.0.get(line).copied()
    }

    /// Lines `line..line + gone` became `came` new ones.
    pub(crate) fn replace(&mut self, line: usize, gone: usize, came: usize) {
        let end = line.saturating_add(gone).min(self.0.len());
        self.0.splice(line.min(end)..end, fresh(came));
    }

    /// The lines in `lines` take new ids.
    pub(crate) fn renew(&mut self, lines: Range<usize>) {
        let end = lines.end.min(self.0.len());
        let start = lines.start.min(end);
        let ids = fresh(end - start);
        self.0[start..end]
            .iter_mut()
            .zip(ids)
            .for_each(|(one, id)| *one = id);
    }
}

impl crate::Document {
    /// Line `at`'s id: a new one each time its text or its colours change.
    pub fn line_id(&self, at: usize) -> Option<u64> {
        self.ids.of(at)
    }

    /// New ids for the lines whose colours `old`'s tree no longer gives.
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
