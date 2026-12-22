//! Where a motion lands on one row's cells: vim's letters, Helix's selections.

use super::cells::width;
use super::row::Row;

/// What a letter is to a word motion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Blank,
    Word,
    Mark,
}

fn class(cells: &[char], at: usize) -> Class {
    let lead = cells[..=at].iter().rposition(|one| *one != '\0');
    match lead.map(|one| cells[one]) {
        None | Some(' ' | '\t') => Class::Blank,
        Some(one) if one.is_alphanumeric() || one == '_' => Class::Word,
        Some(_) => Class::Mark,
    }
}

/// A word motion: `w`, `e` or `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Word {
    Next,
    End,
    Back,
}

fn blank(cells: &[char], at: usize) -> bool {
    class(cells, at) == Class::Blank
}

/// The last cell of the run of one class `at` stands in.
fn run_end(cells: &[char], at: usize) -> usize {
    let kind = class(cells, at);
    let mut to = at;
    while to + 1 < cells.len() && class(cells, to + 1) == kind {
        to += 1;
    }
    to
}

fn run_start(cells: &[char], at: usize) -> usize {
    let kind = class(cells, at);
    let mut to = at;
    while to > 0 && class(cells, to - 1) == kind {
        to -= 1;
    }
    to
}

/// The word `word` lands on from cell `at`, as its anchor and the cursor; `None` past the row's end.
pub fn word(cells: &[char], at: usize, word: Word) -> Option<(usize, usize)> {
    let len = cells.len();
    let at = at.min(len);
    match word {
        Word::Next => {
            let mut to = at;
            if to < len && !blank(cells, to) {
                to = run_end(cells, to) + 1;
            }
            while to < len && blank(cells, to) {
                to += 1;
            }
            (to < len).then(|| (run_end(cells, to), to))
        }
        Word::End => {
            let mut to = at + 1;
            while to < len && blank(cells, to) {
                to += 1;
            }
            (to < len).then(|| (run_start(cells, to), run_end(cells, to)))
        }
        Word::Back => {
            let mut to = at.checked_sub(1)?;
            while to > 0 && blank(cells, to) {
                to -= 1;
            }
            let to = (!blank(cells, to)).then(|| run_start(cells, to))?;
            Some((run_end(cells, to), to))
        }
    }
}

/// The word `word` lands on in a row it reaches: the first after the row before, the last before the row after.
pub fn reached(cells: &[char], word: Word) -> Option<(usize, usize)> {
    let mut letters = (0..cells.len()).filter(|one| !blank(cells, *one));
    match word {
        Word::Back => {
            let last = letters.next_back()?;
            Some((last, run_start(cells, last)))
        }
        Word::Next => {
            let first = letters.next()?;
            Some((run_end(cells, first), first))
        }
        Word::End => {
            let first = letters.next()?;
            Some((first, run_end(cells, first)))
        }
    }
}

/// `f`, `t`, `F` or `T`: a letter sought forward or back, landed on or stopped before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seek {
    pub back: bool,
    pub before: bool,
}

/// Where `seek` for `letter` lands from cell `at`.
pub fn sought(cells: &[char], at: usize, (seek, letter): (Seek, char)) -> Option<usize> {
    let found = match seek.back {
        false => (at + 1 + usize::from(seek.before)..cells.len()).find(|one| cells[*one] == letter),
        true => (0..at.saturating_sub(usize::from(seek.before)))
            .rev()
            .find(|one| cells[*one] == letter),
    }?;
    Some(match (seek.before, seek.back) {
        (false, _) => found,
        (true, false) => found - 1,
        (true, true) => found + 1,
    })
}

/// The first cell that is not blank, as `^` lands.
pub fn first_letter(cells: &[char]) -> usize {
    (0..cells.len())
        .find(|one| class(cells, *one) != Class::Blank)
        .unwrap_or(0)
}

/// The cell `at` stands on once a wide letter's second cell is read as its first.
pub fn lead(cells: &[char], at: usize) -> usize {
    let Some(last) = cells.len().checked_sub(1) else {
        return 0;
    };
    let cells = &cells[..=at.min(last)];
    cells.iter().rposition(|one| *one != '\0').unwrap_or(0)
}

/// Each span of `row` that holds a letter, as a table's column: its first cell and past its last.
pub fn fields<T: Clone>(row: &Row<T>) -> Vec<(usize, usize)> {
    let mut at = 0;
    let mut out = Vec::new();
    for span in &row.spans {
        let wide = span.width();
        let said = width(span.text.trim_end());
        if span.mark.is_some() || !span.text.trim().is_empty() {
            out.push((at, at + said.max(1)));
        }
        at += wide;
    }
    out
}
