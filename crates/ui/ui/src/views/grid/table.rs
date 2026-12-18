//! Columns of whole cells under a header that sorts them and drags their edges.

use std::cell::RefCell;
use std::rc::Rc;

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

/// What a header's label sorts and what its edge drags, by column.
pub(crate) type Aims<'a> = &'a dyn Fn(usize, &str) -> (Target, Target);

/// A table's columns: each label and its cells, after `inset` blank cells.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Table {
    pub labels: Vec<String>,
    pub wide: Vec<usize>,
    pub inset: usize,
}

impl Table {
    /// Each column as dragged, else as wide as its widest cell; `fill` takes what is left.
    pub(crate) fn fitted(
        (labels, widest): (Vec<String>, Vec<usize>),
        (fill, dragged): (usize, Option<&Widths>),
        (inset, cols): (usize, usize),
    ) -> Self {
        let cols = cols.saturating_sub(inset);
        let held = |label: &String| dragged.and_then(|one| one.get(label)).copied();
        let mut wide: Vec<usize> = labels
            .iter()
            .zip(widest)
            .map(|(label, widest)| match held(label) {
                Some(cells) => (cells as usize).max(1),
                None => widest.max(super::width(label) + 2),
            })
            .collect();
        let gaps = GAP * wide.len().saturating_sub(1);
        let others = wide.iter().enumerate().filter(|(at, _)| *at != fill);
        let others: usize = others.map(|(_, one)| one).sum();
        if labels.get(fill).is_some_and(|label| held(label).is_none()) {
            wide[fill] = cols.saturating_sub(others + gaps).max(LEAST);
        }
        let (room, wanted) = (cols.saturating_sub(gaps), wide.iter().sum::<usize>());
        if wanted > room {
            let squeezed = |one: &usize| (one * room / wanted.max(1)).max(1);
            wide = wide.iter().map(squeezed).collect();
        }
        Self {
            labels,
            wide,
            inset,
        }
    }

    /// Fitted to the rows' `cells`, the last column filling.
    pub(crate) fn over(
        labels: &[&str],
        cells: &[Vec<Span>],
        (dragged, inset, cols): (Option<&Widths>, usize, usize),
    ) -> Self {
        let mut widest = vec![0; labels.len()];
        for row in cells {
            for (at, cell) in row.iter().enumerate().take(labels.len()) {
                widest[at] = widest[at].max(cell.width());
            }
        }
        let labels = labels.iter().map(|one| one.to_string()).collect();
        let fill = widest.len().saturating_sub(1);
        Self::fitted((labels, widest), (fill, dragged), (inset, cols))
    }

    /// Rows with no header, each cell padded to its column's widest; the last left as it is.
    pub(crate) fn listed<'a>(rows: Vec<Vec<Span<'a>>>) -> Vec<Vec<Span<'a>>> {
        let mut wide: Vec<usize> = Vec::new();
        for (at, cell) in rows.iter().flat_map(|row| row.iter().enumerate()) {
            match wide.get_mut(at) {
                Some(one) => *one = (*one).max(cell.width()),
                None => wide.push(cell.width()),
            }
        }
        let padded = |row: Vec<Span<'a>>| {
            let last = row.len().saturating_sub(1);
            let mut out = Vec::with_capacity(row.len() * 2);
            for (at, cell) in row.into_iter().enumerate() {
                let pad = wide[at] - cell.width() + GAP;
                out.push(cell);
                if at < last {
                    out.push(Span::gap(pad));
                }
            }
            out
        };
        rows.into_iter().map(padded).collect()
    }

    /// The column labelled `label`.
    pub(crate) fn at(&self, label: &str) -> Option<usize> {
        self.labels.iter().position(|one| one == label)
    }

    /// The labels in capitals, the sorted one lit with its caret; each a sort, its edge a drag.
    pub(crate) fn header(&self, sort: Option<(usize, bool)>, aims: Aims) -> Row<'static> {
        let mut row = Row::blank();
        row.to(self.inset);
        for (at, (label, cols)) in self.labels.iter().zip(&self.wide).enumerate() {
            let sort = sort.filter(|(one, _)| *one == at).map(|(_, down)| down);
            let role = if sort.is_some() {
                Role::Text
            } else {
                Role::Faint
            };
            let ((on, edge), end) = (aims(at, label), row.width() + cols);
            let room = cols.saturating_sub(2 * usize::from(sort.is_some()));
            row.push(Span::named(cut_end(label, room), role).on(on.clone()));
            if let Some(descending) = sort {
                let mut caret = Span::icon(Mark::Down, role);
                caret.mark = Some((Mark::Down, if descending { 0 } else { Mark::UPWARDS }));
                row.push(Span::gap(1).on(on.clone()))
                    .push(caret.on(on.clone()));
            }
            if end > row.width() {
                row.push(Span::gap(end - row.width()).on(on));
            }
            row.push(Span::gap(GAP).on(edge));
        }
        row
    }

    /// Each column's first cell and its cells.
    pub(crate) fn columns(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let firsts = self.wide.iter().scan(self.inset, |from, cols| {
            let at = *from;
            *from += cols + GAP;
            Some(at)
        });
        firsts.zip(self.wide.iter().copied())
    }

    /// A row of `cells`, each at its column and cut to it.
    pub(crate) fn row<'a>(&self, cells: Vec<Span<'a>>) -> Row<'a> {
        let mut row = Row::blank();
        for (mut cell, (from, cols)) in cells.into_iter().zip(self.columns()) {
            row.to(from);
            if cell.mark.is_none() && cell.width() > cols {
                cell.text = cut_end(&cell.text, cols).into();
            }
            row.push(cell);
        }
        row
    }
}

/// A sort and an edge named by the column's label.
pub(crate) fn by_label(_: usize, label: &str) -> (Target, Target) {
    let label = label.to_string();
    (
        Target::ResourceSort(label.clone()),
        Target::ResourceEdge(label),
    )
}

/// A value kept across frames while its stamp and the width hold.
#[derive(Debug, Default)]
pub(crate) struct Cached<T>(RefCell<Option<Stamped<T>>>);

/// A value and the stamp and width it was built for.
type Stamped<T> = ((u64, usize), Rc<T>);

impl<T> Cached<T> {
    /// The value for `stamp` at `cols`, built again only when either moved.
    pub(crate) fn of(&self, stamp: (u64, usize), build: impl FnOnce() -> T) -> Rc<T> {
        let mut kept = self.0.borrow_mut();
        if let Some((at, value)) = kept.as_ref()
            && *at == stamp
        {
            return value.clone();
        }
        let value = Rc::new(build());
        *kept = Some((stamp, value.clone()));
        value
    }

    /// The value last built.
    pub(crate) fn last(&self) -> Option<Rc<T>> {
        self.0.borrow().as_ref().map(|(_, value)| value.clone())
    }
}

impl<T> Clone for Cached<T> {
    fn clone(&self) -> Self {
        Self(RefCell::new(self.0.borrow().clone()))
    }
}

impl<T> PartialEq for Cached<T> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
