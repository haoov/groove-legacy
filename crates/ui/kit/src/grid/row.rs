//! One row of a grid: spans from the left, spans against the right, what its keys and a click do.

use groove_types::Timestamp;

use crate::base::style::Role;

use super::ink::Ink;
pub use super::span::Span;

/// A row held: its block's key, its item's id, and its row in the item.
pub type RowKey = (u64, u64, usize);

/// How a span's characters are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Words to read, in the light face.
    Thin,
    /// What names something, in the regular face.
    Named,
    /// Bold words in prose.
    Strong,
    Em,
    Code,
    /// What enter or ctrl+click opens, underlined.
    Link,
}

/// What `za` opens or closes, whether the row is its head, which stays held, and whether it is open.
#[derive(Debug, Clone, PartialEq)]
pub struct Folding<T> {
    pub target: T,
    pub head: bool,
    pub open: bool,
}

/// What stands under a row's characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ground {
    #[default]
    Plain,
    /// A field being typed.
    Well,
    /// A block of code in prose.
    Code,
    /// A quoted row: a rule down its left edge.
    Quote,
    /// What a terminal printed.
    Deep,
    /// A row that waits on the user or tells of a failure, tinted in its role.
    Tint(Role),
    /// A terminal's chip: the deep ground `n` cells wide, edged.
    Boxed(usize),
    /// A chosen tab: its role's colour, tinted.
    Chosen(Role),
    /// A role's own colour, its text dark on it: the key mode's badge.
    Solid(Role),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row<'a, T> {
    pub spans: Vec<Span<'a, T>>,
    /// Against the right edge; the spans are cut where they would meet it.
    pub end: Vec<Span<'a, T>>,
    /// The end while the pointer stands on the row.
    pub hovered: Option<Vec<Span<'a, T>>>,
    /// What a click on the row does, and `enter` unless `enter` says otherwise.
    pub target: Option<T>,
    pub enter: Option<T>,
    pub fold: Option<Folding<T>>,
    /// The letter keys the row answers.
    pub acts: Vec<(char, T)>,
    pub ground: Ground,
    /// The cell the ground starts at.
    pub inset: usize,
    /// What `h` and `l` press.
    pub sides: Option<[T; 2]>,
    /// The caret's cell in a field being typed.
    pub caret: Option<usize>,
    /// The caret is NORMAL's block on its cell.
    pub block: bool,
    /// The cells a field's selection covers, from the first to past the last.
    pub selected: Option<(usize, usize)>,
    /// It goes on the row above: the walk passes over it, the held band covers both.
    pub joined: bool,
}

impl<T> Default for Row<'_, T> {
    fn default() -> Self {
        Self {
            spans: Vec::new(),
            end: Vec::new(),
            hovered: None,
            target: None,
            enter: None,
            fold: None,
            acts: Vec::new(),
            ground: Ground::Plain,
            inset: 0,
            sides: None,
            caret: None,
            block: false,
            selected: None,
            joined: false,
        }
    }
}

impl<'a, T: Clone> Row<'a, T> {
    pub fn blank() -> Self {
        Self::default()
    }

    pub fn of(spans: Vec<Span<'a, T>>) -> Self {
        Self {
            spans,
            ..Self::default()
        }
    }

    /// The row with its text owned.
    pub fn owned(self) -> Row<'static, T> {
        let owned = |spans: Vec<Span<'a, T>>| spans.into_iter().map(Span::owned).collect();
        Row {
            spans: owned(self.spans),
            end: owned(self.end),
            hovered: self.hovered.map(owned),
            ..self
        }
    }

    pub fn push(&mut self, span: Span<'a, T>) -> &mut Self {
        self.spans.push(span);
        self
    }

    /// Blank cells up to cell `at`.
    pub fn to(&mut self, at: usize) -> &mut Self {
        let wide = self.width();
        if at > wide {
            self.spans.push(Span::gap(at - wide));
        }
        self
    }

    /// The cells the spans from the left take.
    pub fn width(&self) -> usize {
        self.spans.iter().map(Span::width).sum()
    }

    /// What `y` copies: the row's words, the end after them.
    pub fn text(&self, now: Timestamp) -> String {
        let said = |spans: &[Span<T>]| -> String {
            let words = spans.iter().filter(|one| one.kept);
            words.map(|one| one.told(now).text.into_owned()).collect()
        };
        let (words, end) = (said(&self.spans), said(&self.end));
        let words = words.trim();
        match end.trim() {
            "" => words.to_string(),
            end => format!("{words}  {end}").trim().to_string(),
        }
    }

    /// Whether a terminal printed it, its cells painted as a terminal's.
    pub fn inked(&self) -> bool {
        let pen = |one: &Span<T>| matches!(one.ink, Ink::Pen(_));
        self.spans.first().is_some_and(pen)
    }

    /// The target `enter` presses.
    pub fn entered(&self) -> Option<&T> {
        self.enter.as_ref().or(self.target.as_ref())
    }
}
