//! A row's marks cut to one of its line's wrapped rows.

use super::{Marks, Outline};
use crate::views::session::diff::faults::Fault;

impl Marks {
    /// The marks over columns `from` to `to` of row `part`, counted from `from`; `tail` on the last.
    pub(in crate::views::session::diff) fn piece(
        &self,
        part: usize,
        (from, to): (usize, usize),
        tail: bool,
    ) -> Marks {
        let clip = |(a, b): (usize, usize)| {
            let (a, b) = (a.max(from), b.min(to));
            (a < b).then(|| (a - from, b - from))
        };
        Marks {
            caret: self
                .caret
                .filter(|at| *at >= from && (*at < to || tail))
                .map(|at| at - from),
            held: self.held.and_then(|(a, b, through)| {
                let (a, b) = (a.max(from), b.min(to));
                (a < b || (a == b && tail && through))
                    .then(|| (a - from, b - from, through && tail))
            }),
            mark: self.mark,
            found: self.found.iter().copied().filter_map(clip).collect(),
            words: self.words.iter().copied().filter_map(clip).collect(),
            standing: self.standing.and_then(clip),
            faults: within(&self.faults, (from, to)),
            outline: outlined(&self.outline, part, clip),
        }
    }
}

/// A piece's share of its line's outline: the occurrences it covers, the guides and fold on its first.
fn outlined(
    whole: &Outline,
    part: usize,
    clip: impl Fn((usize, usize)) -> Option<(usize, usize)>,
) -> Outline {
    Outline {
        occurs: whole.occurs.iter().copied().filter_map(clip).collect(),
        guides: match part {
            0 => whole.guides.clone(),
            _ => Vec::new(),
        },
        fold: whole.fold.filter(|_| part == 0),
    }
}

/// The faults over columns `from` to `to`, counted from `from`.
fn within(faults: &[Fault], (from, to): (usize, usize)) -> Vec<Fault> {
    faults
        .iter()
        .filter_map(|(a, b, severity)| {
            let (a, b) = ((*a).max(from), (*b).min(to));
            (a < b).then(|| (a - from, b - from, *severity))
        })
        .collect()
}
