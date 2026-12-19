//! Characters on consecutive cells of a row, in one face and ink.

use std::borrow::Cow;

use groove_types::Timestamp;

use crate::base::mark::Mark;
use crate::base::style::Role;
use crate::widgets::Bar;

use super::ink::{Ink, Pen};
use super::row::{Face, Ground};
use super::since::Since;

/// Characters on consecutive cells, in one face and ink, a click where it has a target.
#[derive(Debug, Clone, PartialEq)]
pub struct Span<'a, T> {
    pub text: Cow<'a, str>,
    pub ink: Ink,
    pub face: Face,
    pub target: Option<T>,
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
    /// What stands under its cells.
    pub ground: Ground,
}

impl<'a, T: Clone> Span<'a, T> {
    pub fn thin(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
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
            ground: Ground::Plain,
        }
    }

    /// Cells a terminal printed in `pen`.
    pub fn pen(text: impl Into<Cow<'a, str>>, pen: Pen) -> Self {
        Self {
            ink: Ink::Pen(pen),
            ..Self::thin(text, Role::Text)
        }
    }

    /// Characters in a syntax colour of the theme.
    pub fn captured(text: impl Into<Cow<'a, str>>, capture: groove_types::Capture) -> Self {
        Self {
            ink: Ink::Capture(capture),
            ..Self::thin(text, Role::Text)
        }
    }

    /// The age of `since`, written at paint.
    pub fn since(since: Since, role: Role) -> Self {
        Self {
            since: Some(since),
            ..Self::thin("", role)
        }
    }

    pub(super) fn owned(self) -> Span<'static, T> {
        Span {
            text: Cow::Owned(self.text.into_owned()),
            ..self
        }
    }

    /// The age of `since` in `cells` held whatever it writes, as a table's cell.
    pub fn since_in(since: Since, role: Role, cells: usize) -> Self {
        Self {
            text: " ".repeat(cells).into(),
            ..Self::since(since, role)
        }
    }

    /// The span with its age written at `now`, padded to the cells it was laid in.
    pub fn told(&self, now: Timestamp) -> Self {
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
    pub fn sign(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            kept: false,
            ..Self::thin(text, role)
        }
    }

    pub fn named(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            face: Face::Named,
            ..Self::thin(text, role)
        }
    }

    /// `width` blank cells.
    pub fn gap(width: usize) -> Self {
        Self::thin(" ".repeat(width), Role::Faint)
    }

    /// An icon on one cell.
    pub fn icon(mark: Mark, role: Role) -> Self {
        Self {
            mark: Some((mark, 0)),
            ..Self::sign(" ", role)
        }
    }

    /// `▾` while open, `▸` while folded.
    pub fn folded(open: bool, role: Role) -> Self {
        let turn = if open { 0 } else { Mark::RIGHTWARDS };
        Self {
            mark: Some((Mark::Down, turn)),
            ..Self::sign(" ", role)
        }
    }

    /// A bar `width` cells wide.
    pub fn bar(width: usize, bar: Bar) -> Self {
        Self {
            bar: Some(bar),
            ..Self::sign(" ".repeat(width), bar.role)
        }
    }

    pub fn on(mut self, target: T) -> Self {
        self.target = Some(target);
        self
    }

    pub fn lit(mut self) -> Self {
        self.lit = true;
        self
    }

    pub fn face(mut self, face: Face) -> Self {
        self.face = face;
        self
    }

    pub fn ground(mut self, ground: Ground) -> Self {
        self.ground = ground;
        self
    }

    pub fn width(&self) -> usize {
        super::width(&self.text)
    }
}
