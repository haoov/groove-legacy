//! A table's rows in columns that share the width, each cell wrapped inside its column.

use super::layout::{Ground, Line, blank, put, style_of};
use super::parse::{Block, Kind};
use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::base::tokens::LEADING;
use crate::text::{elide, words};

pub(super) fn laid<A: App>(
    ctx: &mut Ctx<'_, A>,
    rows: &[Block],
    (top, width): (f32, f32),
    role: Role,
) -> Vec<Line> {
    let base = ctx.styles.prose(0, role);
    let tall = (base.size * LEADING).round();
    let columns = columns(ctx, rows, width, role);
    let mut lines: Vec<Line> = Vec::new();
    for row in rows {
        let head = matches!(row.kind, Kind::Row { head: true });
        let y = lines.last().map_or(top, |one| one.y + one.h);
        let cells: Vec<Vec<Line>> = (0..columns.len())
            .map(|cell| wrapped(ctx, row, cell, columns[cell], (role, head, tall)))
            .collect();
        let count = cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
        let mut laid: Vec<Line> = (0..count)
            .map(|at| blank(y + at as f32 * tall, tall, None, row.quoted))
            .collect();
        for cell in cells {
            for (at, one) in cell.into_iter().enumerate() {
                laid[at].pieces.extend(one.pieces);
            }
        }
        if let Some(last) = laid.last_mut().filter(|_| head) {
            last.ground = Ground::Head;
        }
        lines.extend(laid);
    }
    lines
}

/// Each column's left edge and width: the narrow ones whole, the rest sharing what is left.
fn columns<A: App>(
    ctx: &mut Ctx<'_, A>,
    rows: &[Block],
    width: f32,
    role: Role,
) -> Vec<(f32, f32)> {
    let count = rows
        .iter()
        .flat_map(|row| row.spans.iter().map(|one| one.cell + 1))
        .max()
        .unwrap_or_default();
    let mut widest = vec![0.0_f32; count];
    for row in rows {
        let head = matches!(row.kind, Kind::Row { head: true });
        for (cell, wide) in widest.iter_mut().enumerate() {
            *wide = wide.max(natural(ctx, row, cell, (role, head)));
        }
    }
    let gap = ctx.tokens.lg;
    let room = (width - gap * count.saturating_sub(1) as f32).max(0.0);
    let given = shared(&widest, room);
    let mut x = 0.0;
    given
        .into_iter()
        .map(|wide| {
            let column = (x, wide);
            x += wide + gap;
            column
        })
        .collect()
}

/// Widths that fit `room`: a column under its fair share keeps its own, the wide ones split the rest.
pub(super) fn shared(widest: &[f32], room: f32) -> Vec<f32> {
    if widest.iter().sum::<f32>() <= room {
        return widest.to_vec();
    }
    let mut given = vec![None; widest.len()];
    let mut left = room;
    loop {
        let open: Vec<usize> = (0..widest.len())
            .filter(|at| given[*at].is_none())
            .collect();
        if open.is_empty() {
            break;
        }
        let fair = left / open.len() as f32;
        let narrow: Vec<usize> = open
            .iter()
            .copied()
            .filter(|at| widest[*at] <= fair)
            .collect();
        if narrow.is_empty() {
            for at in open {
                given[at] = Some(fair);
            }
            break;
        }
        for at in narrow {
            given[at] = Some(widest[at]);
            left -= widest[at];
        }
    }
    given.into_iter().map(Option::unwrap_or_default).collect()
}

fn natural<A: App>(
    ctx: &mut Ctx<'_, A>,
    row: &Block,
    cell: usize,
    (role, head): (Role, bool),
) -> f32 {
    let base = ctx.styles.prose(0, role);
    let spans = row.spans.iter().filter(|one| one.cell == cell);
    spans
        .map(|span| {
            let style = ctx
                .styles
                .emphasised(style_of(ctx, span, base, role), head, span.em);
            ctx.measure(&span.text, &style)
        })
        .sum()
}

/// One cell's words wrapped inside its column; a word wider than the column elided.
fn wrapped<A: App>(
    ctx: &mut Ctx<'_, A>,
    row: &Block,
    cell: usize,
    (left, w): (f32, f32),
    (role, head, tall): (Role, bool, f32),
) -> Vec<Line> {
    let base = ctx.styles.prose(0, role);
    let end = left + w;
    let mut lines = vec![blank(0.0, tall, None, false)];
    let mut x = left;
    for span in row.spans.iter().filter(|one| one.cell == cell) {
        let style = ctx
            .styles
            .emphasised(style_of(ctx, span, base, role), head, span.em);
        let text = span.text.replace('\n', " ");
        for word in words(&text) {
            let wide = ctx.measure(word.trim_end(), &style);
            if x > left && x + wide > end {
                lines.push(blank(0.0, tall, None, false));
                x = left;
            }
            if x == left && word.trim().is_empty() {
                continue;
            }
            let mut word = word.to_string();
            if x + wide > end {
                word = elide(ctx, word.trim_end(), &style, end - x);
            }
            let step = ctx.measure(&word, &style);
            if let Some(line) = lines.last_mut() {
                put(line, (x, step), &word, style, span);
            }
            x += step;
        }
    }
    lines
}
