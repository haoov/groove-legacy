//! One row of a grid: spans from the left, spans against the right, what its keys and a click do.

use std::borrow::Cow;

use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use crate::hit::Target;

/// A row held: its block's key, and its row in the block.
pub type RowKey = (u64, usize);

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

/// Characters on consecutive cells, in one face and role, a click where it has a target.
#[derive(Debug, Clone)]
pub(crate) struct Span<'a> {
    pub text: Cow<'a, str>,
    pub role: Role,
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
}

impl<'a> Span<'a> {
    pub(crate) fn thin(text: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self {
            text: text.into(),
            role,
            face: Face::Thin,
            target: None,
            mark: None,
            kept: true,
            lit: false,
            bar: None,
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
        self.text.chars().count()
    }
}

/// What `space` opens or closes, and the row it leaves held.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fold {
    pub target: Target,
    pub head: RowKey,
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

#[derive(Debug, Clone, Default)]
pub(crate) struct Row<'a> {
    pub spans: Vec<Span<'a>>,
    /// Against the right edge; the spans are cut where they would meet it.
    pub end: Vec<Span<'a>>,
    /// The end while the pointer stands on the row.
    pub hovered: Option<Vec<Span<'a>>>,
    /// What a click on the row does, and `enter` unless `enter` says otherwise.
    pub target: Option<Target>,
    pub enter: Option<Target>,
    pub fold: Option<Fold>,
    /// The letter keys the row answers.
    pub acts: Vec<(char, Target)>,
    pub ground: Ground,
    /// The cell the ground starts at.
    pub inset: usize,
    /// What `h` and `l` press.
    pub sides: Option<[Target; 2]>,
    /// The caret's cell in a field being typed.
    pub caret: Option<usize>,
    /// A rule over the row, under it: where a carried row would land.
    pub drop: (bool, bool),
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
    pub(crate) fn text(&self) -> String {
        let said = |spans: &[Span]| -> String {
            let words = spans.iter().filter(|one| one.kept);
            words.map(|one| one.text.as_ref()).collect()
        };
        let (words, end) = (said(&self.spans), said(&self.end));
        let words = words.trim();
        match end.trim() {
            "" => words.to_string(),
            end => format!("{words}  {end}").trim().to_string(),
        }
    }

    /// The target `enter` presses.
    pub(crate) fn entered(&self) -> Option<&Target> {
        self.enter.as_ref().or(self.target.as_ref())
    }
}
