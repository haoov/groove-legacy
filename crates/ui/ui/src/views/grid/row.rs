//! One row of a grid: spans from the left, spans against the right, what its keys and a click do.

use std::borrow::Cow;

use groove_types::Timestamp;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use super::ink::{Ink, Pen};
use super::since::Since;
use crate::hit::Target;

/// A row held: its block's key, its item's id, and its row in the item.
pub type RowKey = (u64, u64, usize);

/// How a span's characters are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Face {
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

/// Characters on consecutive cells, in one face and ink, a click where it has a target.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Span<'a> {
    pub text: Cow<'a, str>,
    pub ink: Ink,
    pub face: Face,
    pub target: Option<Target>,
    /// An icon from the span's first cell, in place of its text, turned by eighths.
    pub mark: Option<(Mark, u8)>,
    /// Whether `y` copies it.
    pub kept: bool,
    /// Whether the pointer lights it, with its neighbours of the same target.
    pub lit: bool,
    /// A bar across its cells, in place of its text.
    pub bar: Option<Bar>,
    /// The age it tells in place of its text.
    pub since: Option<Since>,
}

impl<'a> Span<'a> {
    pub(crate) fn thin(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            text: text.into(),
            ink: Ink::Role(role),
            face: Face::Thin,
            target: None,
            mark: None,
            kept: true,
            lit: false,
            bar: None,
            since: None,
        }
    }

    /// Cells a terminal printed in `pen`.
    pub(crate) fn pen(text: impl Into<Cow<'a, str>>, pen: Pen) -> Self {
        Self {
            ink: Ink::Pen(pen),
            ..Self::thin(text, Role::Text)
        }
    }

    /// Characters in a syntax colour of the theme.
    pub(crate) fn captured(text: impl Into<Cow<'a, str>>, capture: groove_types::Capture) -> Self {
        Self {
            ink: Ink::Capture(capture),
            ..Self::thin(text, Role::Text)
        }
    }

    /// The age of `since`, written at paint.
    pub(crate) fn since(since: Since, role: Role) -> Self {
        Self {
            since: Some(since),
            ..Self::thin("", role)
        }
    }

    fn owned(self) -> Span<'static> {
        Span {
            text: Cow::Owned(self.text.into_owned()),
            ..self
        }
    }

    /// The age of `since` in `cells` held whatever it writes, as a table's cell.
    pub(crate) fn since_in(since: Since, role: Role, cells: usize) -> Self {
        Self {
            text: " ".repeat(cells).into(),
            ..Self::since(since, role)
        }
    }

    /// The span with its age written at `now`, padded to the cells it was laid in.
    pub(crate) fn told(&self, now: Timestamp) -> Self {
        let Some(since) = self.since else {
            return self.clone();
        };
        let mut text = since.text(now);
        let short = self.width().saturating_sub(super::width(&text));
        text.push_str(&" ".repeat(short));
        Self {
            text: text.into(),
            ..self.clone()
        }
    }

    /// A sign drawn on its cells that `y` leaves out: a gutter, a bullet, a fold.
    pub(crate) fn sign(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            kept: false,
            ..Self::thin(text, role)
        }
    }

    pub(crate) fn named(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            face: Face::Named,
            ..Self::thin(text, role)
        }
    }

    /// `width` blank cells.
    pub(crate) fn gap(width: usize) -> Self {
        Self::thin(" ".repeat(width), Role::Faint)
    }

    /// An icon on one cell.
    pub(crate) fn icon(mark: Mark, role: Role) -> Self {
        Self {
            mark: Some((mark, 0)),
            ..Self::sign(" ", role)
        }
    }

    /// `▾` while open, `▸` while folded.
    pub(crate) fn folded(open: bool, role: Role) -> Self {
        let turn = if open { 0 } else { Mark::RIGHTWARDS };
        Self {
            mark: Some((Mark::Down, turn)),
            ..Self::sign(" ", role)
        }
    }

    /// A bar `width` cells wide.
    pub(crate) fn bar(width: usize, bar: Bar) -> Self {
        Self {
            bar: Some(bar),
            ..Self::sign(" ".repeat(width), bar.role)
        }
    }

    pub(crate) fn on(mut self, target: Target) -> Self {
        self.target = Some(target);
        self
    }

    pub(crate) fn lit(mut self) -> Self {
        self.lit = true;
        self
    }

    pub(crate) fn face(mut self, face: Face) -> Self {
        self.face = face;
        self
    }

    pub(crate) fn width(&self) -> usize {
        super::width(&self.text)
    }
}

/// What `space` opens or closes, and whether the row is its head, which stays held.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Folding {
    pub target: Target,
    pub head: bool,
}

/// What stands under a row's characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Ground {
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
}

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Row<'a> {
    pub spans: Vec<Span<'a>>,
    /// Against the right edge; the spans are cut where they would meet it.
    pub end: Vec<Span<'a>>,
    /// The end while the pointer stands on the row.
    pub hovered: Option<Vec<Span<'a>>>,
    /// What a click on the row does, and `enter` unless `enter` says otherwise.
    pub target: Option<Target>,
    pub enter: Option<Target>,
    pub fold: Option<Folding>,
    /// The letter keys the row answers.
    pub acts: Vec<(char, Target)>,
    pub ground: Ground,
    /// The cell the ground starts at.
    pub inset: usize,
    /// What `h` and `l` press.
    pub sides: Option<[Target; 2]>,
    /// The caret's cell in a field being typed.
    pub caret: Option<usize>,
    /// It goes on the row above: the walk passes over it, the held band covers both.
    pub joined: bool,
}

impl<'a> Row<'a> {
    pub(crate) fn blank() -> Self {
        Self::default()
    }

    pub(crate) fn of(spans: Vec<Span<'a>>) -> Self {
        Self {
            spans,
            ..Self::default()
        }
    }

    /// The row with its text owned.
    pub(crate) fn owned(self) -> Row<'static> {
        let owned = |spans: Vec<Span<'a>>| spans.into_iter().map(Span::owned).collect();
        Row {
            spans: owned(self.spans),
            end: owned(self.end),
            hovered: self.hovered.map(owned),
            ..self
        }
    }

    pub(crate) fn push(&mut self, span: Span<'a>) -> &mut Self {
        self.spans.push(span);
        self
    }

    /// Blank cells up to cell `at`.
    pub(crate) fn to(&mut self, at: usize) -> &mut Self {
        let wide = self.width();
        if at > wide {
            self.spans.push(Span::gap(at - wide));
        }
        self
    }

    /// The cells the spans from the left take.
    pub(crate) fn width(&self) -> usize {
        self.spans.iter().map(Span::width).sum()
    }

    /// What `y` copies: the row's words, the end after them.
    pub(crate) fn text(&self, now: Timestamp) -> String {
        let said = |spans: &[Span]| -> String {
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
    pub(crate) fn inked(&self) -> bool {
        let pen = |one: &Span| matches!(one.ink, Ink::Pen(_));
        self.spans.first().is_some_and(pen)
    }

    /// The target `enter` presses.
    pub(crate) fn entered(&self) -> Option<&Target> {
        self.enter.as_ref().or(self.target.as_ref())
    }
}
