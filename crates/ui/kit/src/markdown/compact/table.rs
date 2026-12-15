//! A table on the grid: its columns share the width, each cell wrapped inside its column.

use super::{Row, put};
use crate::markdown::parse::{Block, Kind, Span};
use crate::text::words;

/// The faint cells between two columns.
const BETWEEN: &str = " │ ";

/// A cell's rows, each its spans and the characters they take.
type Cell = Vec<(Vec<Span>, usize)>;

/// `rows` as grid rows at most `cols` wide, a rule under the head.
pub(super) fn table(rows: &[Block], cols: usize) -> Vec<Row> {
    let Some(first) = rows.first() else {
        return Vec::new();
    };
    let count = rows
        .iter()
        .flat_map(|row| row.spans.iter().map(|one| one.cell + 1))
        .max()
        .unwrap_or(1);
    let room = cols.saturating_sub(first.depth * 2 + BETWEEN.chars().count() * (count - 1));
    let widths = widths(rows, count, room);
    let shell = Row {
        depth: first.depth,
        quoted: first.quoted,
        ..Row::default()
    };
    let mut out = Vec::new();
    for row in rows {
        let head = matches!(row.kind, Kind::Row { head: true });
        let cells: Vec<Cell> = (0..count)
            .map(|at| wrapped(row, at, widths[at], head))
            .collect();
        let tall = cells.iter().map(Vec::len).max().unwrap_or(1);
        for line in 0..tall {
            out.push(Row {
                spans: lined(&cells, &widths, line),
                ..shell.clone()
            });
        }
        if head {
            let ruled: Vec<String> = widths.iter().map(|wide| "─".repeat(*wide)).collect();
            out.push(Row {
                spans: vec![rule(&ruled.join("─┼─"))],
                ..shell.clone()
            });
        }
    }
    out
}

/// Each column's width: the narrow ones whole, the wide ones sharing what is left.
fn widths(rows: &[Block], count: usize, room: usize) -> Vec<usize> {
    let mut widest = vec![0.0_f32; count];
    for row in rows {
        for (at, wide) in widest.iter_mut().enumerate() {
            let spans = row.spans.iter().filter(|one| one.cell == at);
            let chars: usize = spans.map(|one| one.text.trim().chars().count() + 1).sum();
            *wide = wide.max(chars.saturating_sub(1) as f32);
        }
    }
    let given = crate::markdown::table::shared(&widest, room as f32);
    given.into_iter().map(|one| (one as usize).max(1)).collect()
}

/// Row `line` of every cell, each padded to its column, the columns apart by a faint bar.
fn lined(cells: &[Cell], widths: &[usize], line: usize) -> Vec<Span> {
    let mut spans = Vec::new();
    for (at, cell) in cells.iter().enumerate() {
        if at > 0 {
            spans.push(rule(BETWEEN));
        }
        let (words, taken) = cell.get(line).cloned().unwrap_or_default();
        spans.extend(words);
        if at + 1 < cells.len() {
            spans.push(rule(&" ".repeat(widths[at].saturating_sub(taken))));
        }
    }
    spans
}

/// Cell `at` of `row` wrapped at `wide`; a word wider than the column broken across rows.
fn wrapped(row: &Block, at: usize, wide: usize, head: bool) -> Cell {
    let mut out: Cell = vec![(Vec::new(), 0)];
    let mut spaced = false;
    for span in row.spans.iter().filter(|one| one.cell == at) {
        let text = span.text.replace('\n', " ");
        for word in words(&text) {
            let chars: Vec<char> = word.trim_end().chars().collect();
            for piece in chars.chunks(wide.max(1)) {
                let taken = out.last().map_or(0, |one| one.1);
                let mut gap = usize::from(taken > 0 && spaced);
                if taken > 0 && taken + gap + piece.len() > wide {
                    out.push((Vec::new(), 0));
                    gap = 0;
                }
                let Some((spans, taken)) = out.last_mut() else {
                    continue;
                };
                let text: String = " ".repeat(gap) + &piece.iter().collect::<String>();
                *taken += text.chars().count();
                let one = Span {
                    text,
                    strong: span.strong || head,
                    ..span.clone()
                };
                put_span(spans, one);
                spaced = false;
            }
            spaced = word.ends_with(' ');
        }
    }
    out
}

fn put_span(spans: &mut Vec<Span>, span: Span) {
    let mut row = Row {
        spans: std::mem::take(spans),
        ..Row::default()
    };
    put(&mut row, span);
    *spans = row.spans;
}

fn rule(text: &str) -> Span {
    Span {
        text: text.to_string(),
        strong: false,
        em: false,
        code: false,
        link: None,
        cell: 0,
        rule: true,
    }
}
