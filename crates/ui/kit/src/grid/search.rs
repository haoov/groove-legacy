//! A search over a grid's rows: where a query stands in a row's cells.

use groove_types::Timestamp;

use super::cells::width;
use super::row::{Row, Span};

/// Where `query` stands in a row: its cells, from the first to past the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit {
    pub cols: (usize, usize),
}

/// Each place `query` stands in `row`, laid `cols` wide; the case counts only when it holds a capital.
pub fn hits<T: Clone>(row: &Row<T>, query: &str, laid: (usize, Timestamp)) -> Vec<Hit> {
    Seeker::new(query).hits(row, laid)
}

/// A query read once for many rows, its buffers kept from one row to the next.
pub struct Seeker {
    wanted: String,
    cased: bool,
    text: String,
    cells: Vec<(usize, usize)>,
}

impl Seeker {
    pub fn new(query: &str) -> Self {
        let cased = query.chars().any(char::is_uppercase);
        let mut wanted = String::new();
        query
            .chars()
            .for_each(|one| folded(&mut wanted, one, cased));
        Self {
            wanted,
            cased,
            text: String::new(),
            cells: Vec::new(),
        }
    }

    /// Each place the query stands in `row`, laid `cols` wide.
    pub fn hits<T: Clone>(&mut self, row: &Row<T>, laid: (usize, Timestamp)) -> Vec<Hit> {
        if self.wanted.is_empty() || !self.holds(row, laid.1) {
            return Vec::new();
        }
        let (text, cells, cased) = (&mut self.text, &mut self.cells, self.cased);
        text.clear();
        cells.clear();
        walk(row, laid, |one, at, wide| {
            folded(text, one, cased);
            cells.resize(text.len(), (at, wide));
        });
        let wanted = &self.wanted;
        let hit = |(at, _): (usize, &str)| {
            let last = cells[at + wanted.len() - 1];
            Hit {
                cols: (cells[at].0, last.0 + last.1),
            }
        };
        text.match_indices(wanted.as_str()).map(hit).collect()
    }

    /// Whether any of the row's text holds the query, read whole before its cells are laid.
    fn holds<T: Clone>(&mut self, row: &Row<T>, now: Timestamp) -> bool {
        self.text.clear();
        let drawn = row.spans.iter().chain(&row.end);
        for span in drawn.filter(|one| one.mark.is_none() && one.bar.is_none()) {
            match span.since {
                Some(_) => self.text.push_str(&span.told(now).text),
                None => self.text.push_str(&span.text),
            }
        }
        match (self.cased, self.text.is_ascii()) {
            (true, _) => {}
            (false, true) => self.text.make_ascii_lowercase(),
            (false, false) => self.text = self.text.to_lowercase(),
        }
        self.text.contains(self.wanted.as_str())
    }
}

/// `one` on the end of `text`, lower case unless the search is `cased`.
fn folded(text: &mut String, one: char, cased: bool) {
    match (cased, one.is_ascii()) {
        (true, _) => text.push(one),
        (false, true) => text.push(one.to_ascii_lowercase()),
        (false, false) => text.extend(one.to_lowercase()),
    }
}

/// The letter on each cell `row` draws: a blank between spans, `'\0'` on a wide letter's second cell.
pub fn cells_of<T: Clone>(row: &Row<T>, laid: (usize, Timestamp)) -> Vec<char> {
    let mut out = Vec::new();
    walk(row, laid, |one, at, wide| {
        out.resize(at, ' ');
        out.push(one);
        out.resize(at + wide, '\0');
    });
    out
}

/// Each letter the row draws, with its first cell and its cells, the end against the right as painted.
fn walk<T: Clone>(
    row: &Row<T>,
    (cols, now): (usize, Timestamp),
    mut each: impl FnMut(char, usize, usize),
) {
    let wide: usize = row.end.iter().map(Span::width).sum();
    let from = cols.saturating_sub(wide);
    let room = if row.end.is_empty() {
        cols
    } else {
        from.saturating_sub(1)
    };
    letters(&row.spans, (0, room), now, &mut each);
    letters(&row.end, (from, cols), now, &mut each);
}

fn letters<T: Clone>(
    spans: &[Span<T>],
    (mut at, room): (usize, usize),
    now: Timestamp,
    each: &mut impl FnMut(char, usize, usize),
) {
    for span in spans {
        let told = match span.since {
            Some(_) => std::borrow::Cow::Owned(span.told(now)),
            None => std::borrow::Cow::Borrowed(span),
        };
        let drawn = told.mark.is_none() && told.bar.is_none();
        let end = (at + told.width()).min(room).max(at);
        for one in told.text.chars().filter(|_| drawn) {
            let wide = match one {
                ' '..='~' => 1,
                _ => width(one.encode_utf8(&mut [0; 4])),
            };
            if at + wide > end {
                break;
            }
            each(one, at, wide);
            at += wide;
        }
        at = end;
    }
}
