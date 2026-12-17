//! Columns of whole cells: their widths, the header that sorts and drags them, a row set in them.

use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::row::{Row, Span};
use super::rule::cut_end;
use crate::columns::Widths;
use crate::hit::Target;

/// The blank cells between two columns, where the left one's edge drags.
pub(crate) const GAP: usize = 2;
/// The fewest cells the column that fills keeps.
const LEAST: usize = 12;

/// Each column's cells across `cols`: as dragged, else its widest, `fill` taking what is left.
pub(crate) fn widths(
    (labels, widest): (&[String], Vec<usize>),
    (fill, dragged): (usize, Option<&Widths>),
    cols: usize,
) -> Vec<usize> {
    let held = |label: &String| dragged.and_then(|one| one.get(label)).copied();
    let mut wide: Vec<usize> = labels
        .iter()
        .zip(widest)
        .map(|(label, widest)| match held(label) {
            Some(cells) => (cells as usize).max(1),
            None => widest.max(label.chars().count() + 2),
        })
        .collect();
    let gaps = GAP * wide.len().saturating_sub(1);
    let others = wide.iter().enumerate().filter(|(at, _)| *at != fill);
    let others: usize = others.map(|(_, one)| one).sum();
    if let Some(label) = labels.get(fill)
        && held(label).is_none()
    {
        wide[fill] = cols.saturating_sub(others + gaps).max(LEAST);
    }
    let room = cols.saturating_sub(gaps);
    let wanted: usize = wide.iter().sum();
    if wanted > room {
        let squeezed = |one: &usize| (one * room / wanted.max(1)).max(1);
        wide = wide.iter().map(squeezed).collect();
    }
    wide
}

/// The labels in capitals, the sorted one lit with its caret; each a sort, its edge a drag.
pub(crate) fn header(
    mut row: Row<'static>,
    (labels, wide): (&[String], &[usize]),
    sort: Option<&(String, bool)>,
) -> Row<'static> {
    for (label, cols) in labels.iter().zip(wide) {
        let sort = sort.filter(|(one, _)| one == label);
        let role = if sort.is_some() {
            Role::Text
        } else {
            Role::Faint
        };
        let (on, end) = (Target::ResourceSort(label.clone()), row.width() + cols);
        let room = cols.saturating_sub(2 * usize::from(sort.is_some()));
        row.push(Span::named(cut_end(label, room), role).on(on.clone()));
        if let Some((_, descending)) = sort {
            let turn = if *descending { 0 } else { Mark::UPWARDS };
            let mut caret = Span::icon(Mark::Down, role);
            caret.mark = Some((Mark::Down, turn));
            row.push(Span::gap(1).on(on.clone()))
                .push(caret.on(on.clone()));
        }
        if end > row.width() {
            row.push(Span::gap(end - row.width()).on(on));
        }
        row.push(Span::gap(GAP).on(Target::ResourceEdge(label.clone())));
    }
    row
}

/// `cells` after what `row` holds, each at its column and cut to it.
pub(crate) fn set<'a>(row: &mut Row<'a>, cells: Vec<Span<'a>>, wide: &[usize]) {
    let mut from = row.width();
    for (mut cell, cols) in cells.into_iter().zip(wide) {
        row.to(from);
        if cell.mark.is_none() && cell.width() > *cols {
            cell.text = cut_end(&cell.text, *cols).into();
        }
        row.push(cell);
        from += cols + GAP;
    }
}

/// The labels, and each column's cells across `cols` fitted to `cells`, the last filling.
pub(crate) fn fitted(
    labels: &[&str],
    cells: &[Vec<Span>],
    (dragged, cols): (Option<&Widths>, usize),
) -> (Vec<String>, Vec<usize>) {
    let labels: Vec<String> = labels.iter().map(|one| one.to_string()).collect();
    let fill = labels.len().saturating_sub(1);
    let wide = widths(
        (&labels, widest(cells, labels.len())),
        (fill, dragged),
        cols,
    );
    (labels, wide)
}

/// Each column's widest cell over `rows`.
fn widest(rows: &[Vec<Span>], count: usize) -> Vec<usize> {
    let mut out = vec![0; count];
    for row in rows {
        for (at, cell) in row.iter().enumerate().take(count) {
            out[at] = out[at].max(cell.width());
        }
    }
    out
}
