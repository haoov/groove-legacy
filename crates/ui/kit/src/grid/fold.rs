//! A head that opens and closes the rows under it: `▾ TITLE ──── end` or `▾ name  end`.

use crate::base::style::Role;

use super::Aim;
use super::field::{Choice, Field};
use super::items::Itemed;
use super::row::{Folding, Row, Span};

/// How the head reads.
pub enum Look<'a, T> {
    /// Across the pane, its dashes in the role.
    Rule(Role),
    /// From cell `inset`, its mark in the role.
    Node(usize, Role),
    /// A row the view lays itself, its mark among its cells.
    Laid(Box<Row<'a, T>>),
}

pub struct Fold<'a, T> {
    pub look: Look<'a, T>,
    pub said: Vec<Span<'a, T>>,
    pub end: Vec<Span<'a, T>>,
    pub target: T,
    pub open: bool,
    /// What `h` and `l` press on the head: the tabs beside the one chosen.
    pub sides: Option<[T; 2]>,
}

impl<'a, T: Clone> Fold<'a, T> {
    pub fn new(look: Look<'a, T>, said: Vec<Span<'a, T>>, (target, open): (T, bool)) -> Self {
        Self {
            look,
            said,
            end: Vec::new(),
            target,
            open,
            sides: None,
        }
    }

    pub fn ended(mut self, end: Vec<Span<'a, T>>) -> Self {
        self.end = end;
        self
    }

    /// Tabs at the head's end, a choice: the chosen one in brackets, `h` and `l` on its neighbours.
    pub fn tabs(mut self, tabs: Vec<(String, bool, T)>) -> Self {
        let all = tabs
            .into_iter()
            .map(|(label, chosen, target)| Choice::new(label, chosen, target));
        let field = Field::Choice(all.collect());
        self.sides = field.sides();
        self.end.extend(field.spans());
        self
    }

    /// What every body row folds back to.
    pub fn back(&self) -> Folding<T> {
        Folding {
            target: self.target.clone(),
            head: false,
            open: true,
        }
    }

    /// The head row `cols` wide.
    pub fn head(self, cols: usize) -> Row<'a, T> {
        let mark = |role| Span::folded(self.open, role);
        let mut row = match self.look {
            Look::Laid(row) => *row,
            Look::Node(inset, role) => {
                let mut row = Row::blank();
                row.to(inset).push(mark(role)).push(Span::gap(1));
                row.spans.extend(self.said);
                row
            }
            Look::Rule(role) => {
                let mut row = Row::of(vec![mark(Role::Faint), Span::gap(1)]);
                row.spans.extend(self.said);
                let wide = row.width() + self.end.iter().map(Span::width).sum::<usize>();
                let dashes = cols.saturating_sub(wide + 2);
                row.push(Span::gap(1));
                row.push(Span::sign("─".repeat(dashes), role));
                row
            }
        };
        row.end.extend(self.end);
        row.sides = self.sides;
        row.fold = Some(Folding {
            target: self.target.clone(),
            head: true,
            open: self.open,
        });
        row.target = Some(self.target);
        row
    }

    /// The head, then `body` while open, each body row folding back to it unless it folds its own.
    pub fn rows(self, cols: usize, body: impl FnOnce() -> Vec<Row<'a, T>>) -> Vec<Row<'a, T>> {
        let (open, back) = (self.open, self.back());
        let mut rows = vec![self.head(cols)];
        if open {
            rows.extend(body().into_iter().map(|mut row| {
                row.fold.get_or_insert_with(|| back.clone());
                row
            }));
        }
        rows
    }

    /// The head as item `head`, then `body`'s items while open, each row folding back to the head.
    pub fn items(
        self,
        (cols, head): (usize, u64),
        body: impl FnOnce() -> Itemed<'a, T>,
    ) -> Itemed<'a, T> {
        let (open, back) = (self.open, self.back());
        let mut out = vec![(head, vec![self.head(cols)])];
        if open {
            let folded = |mut row: Row<'a, T>| {
                row.fold.get_or_insert_with(|| back.clone());
                row
            };
            let body = body().into_iter();
            out.extend(body.map(|(id, rows)| (id, rows.into_iter().map(folded).collect())));
        }
        out
    }
}

impl<'a, T: Aim> Fold<'a, T> {
    /// `▾ TITLE ────` folding the card `key`, its dashes quieter than its title.
    pub fn card(title: String, role: Role, (key, open): (&str, bool)) -> Self {
        Self::carded(vec![Span::named(title, role)], role, (key, open))
    }

    /// A card whose title is `said`, its dashes in `role` or quieter.
    pub fn carded(said: Vec<Span<'a, T>>, role: Role, (key, open): (&str, bool)) -> Self {
        let dashes = match role {
            Role::Faint => Role::Ghost,
            other => other,
        };
        Self::new(Look::Rule(dashes), said, (T::card(key.to_string()), open))
    }
}
