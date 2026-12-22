//! One value on a row: a toggle, a choice, a state, a count, a pick or words being typed.

use std::borrow::Cow;

use crate::base::style::Role;

use super::row::{Row, Span};

/// One of a choice's options, in its role while not chosen.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice<T> {
    pub label: String,
    pub role: Role,
    pub chosen: bool,
    pub target: T,
}

impl<T> Choice<T> {
    pub fn new(label: String, chosen: bool, target: T) -> Self {
        Self {
            label,
            role: Role::Faint,
            chosen,
            target,
        }
    }

    pub fn role(self, role: Role) -> Self {
        Self { role, ..self }
    }
}

/// Words being typed: the hint while empty, a dot a character when secret.
#[derive(Debug, Clone, PartialEq)]
pub struct Typed<T> {
    pub text: String,
    pub hint: &'static str,
    pub secret: bool,
    /// The characters before the caret, while it has the keys.
    pub caret: Option<usize>,
    /// The caret is NORMAL's block.
    pub block: bool,
    /// The characters selected, from the first to past the last.
    pub selected: Option<(usize, usize)>,
    pub target: T,
}

/// The fewest cells a text field takes.
const TYPED: usize = 24;

#[derive(Debug, Clone, PartialEq)]
pub enum Field<'a, T> {
    Toggle {
        label: String,
        on: bool,
        target: T,
    },
    Choice(Vec<Choice<T>>),
    /// A state in its role, and the act beside it.
    State {
        shown: Cow<'a, str>,
        role: Role,
        act: Option<(&'static str, T)>,
    },
    /// A number between the step down, when it has one, and the step up.
    Count {
        shown: String,
        less: Option<T>,
        more: T,
    },
    /// A value as what picks another.
    Pick {
        shown: String,
        role: Role,
        target: T,
    },
    Text(Typed<T>),
}

impl<'a, T: Clone> Field<'a, T> {
    /// A state with no act.
    pub fn state(shown: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self::State {
            shown: shown.into(),
            role,
            act: None,
        }
    }

    /// An act alone.
    pub fn act(word: &'static str, target: T) -> Self {
        Self::State {
            shown: Cow::Borrowed(""),
            role: Role::Faint,
            act: Some((word, target)),
        }
    }

    /// `ON` or `OFF`, either a click.
    pub fn switch(on: bool, target: T) -> Self {
        let label = if on { "ON" } else { "OFF" };
        Self::Toggle {
            label: label.into(),
            on,
            target,
        }
    }

    /// What `h` and `l` press: a choice's neighbours, a count's steps.
    pub fn sides(&self) -> Option<[T; 2]> {
        match self {
            Field::Choice(all) => {
                let at = all.iter().position(|one| one.chosen)?;
                let side = |one: usize| all[one.min(all.len() - 1)].target.clone();
                Some([side(at.saturating_sub(1)), side(at + 1)])
            }
            Field::Count { less, more, .. } => Some([less.clone()?, more.clone()]),
            _ => None,
        }
    }

    /// What `enter` presses.
    pub fn entered(&self) -> Option<T> {
        match self {
            Field::Toggle { target, .. } | Field::Pick { target, .. } => Some(target.clone()),
            Field::State { act, .. } => act.as_ref().map(|(_, target)| target.clone()),
            Field::Count { more, .. } => Some(more.clone()),
            Field::Text(text) => Some(text.target.clone()),
            Field::Choice(_) => None,
        }
    }

    /// The caret's cell from the field's first, while it has the keys.
    pub fn caret(&self) -> Option<usize> {
        let Field::Text(text) = self else {
            return None;
        };
        let before: String = text.text.chars().take(text.caret?).collect();
        Some(super::width(&masked(&before, text.secret)))
    }

    pub fn block(&self) -> bool {
        matches!(self, Field::Text(text) if text.block)
    }

    /// The cells selected from the field's first, while it has the keys.
    pub fn selected(&self) -> Option<(usize, usize)> {
        let Field::Text(text) = self else {
            return None;
        };
        let (from, to) = text.selected?;
        let cells = |at: usize| {
            let before: String = text.text.chars().take(at).collect();
            super::width(&masked(&before, text.secret))
        };
        Some((cells(from), cells(to)))
    }

    pub fn spans(self) -> Vec<Span<'a, T>> {
        let mut out = Vec::new();
        match self {
            Field::Toggle { label, on, target } => {
                boxed(&mut out, label, (on, Role::Faint, target))
            }
            Field::Choice(all) => {
                for one in all {
                    boxed(&mut out, one.label, (one.chosen, one.role, one.target));
                }
            }
            Field::State { shown, role, act } => {
                if !shown.is_empty() {
                    out.push(Span::thin(shown, role));
                }
                acted(&mut out, act);
            }
            Field::Count { shown, less, more } => counted(&mut out, shown, (less, more)),
            Field::Pick {
                shown,
                role,
                target,
            } => framed(&mut out, shown, (role, target)),
            Field::Text(text) => out.push(typed(text)),
        }
        out
    }

    /// The field as one span, as a table's cell holds it.
    pub fn cell(self) -> Span<'a, T> {
        let spans = self.spans();
        let role = spans.iter().find(|one| !one.text.trim().is_empty());
        let role = role.map_or(Role::Faint, |one| one.ink.role());
        let target = spans.iter().find_map(|one| one.target.clone());
        let text: String = spans.iter().map(|one| one.text.as_ref()).collect();
        let span = Span::named(text.trim_start().to_string(), role);
        match target {
            Some(target) => span.on(target),
            None => span,
        }
    }

    /// The field alone on a row, from its first cell.
    pub fn row(self) -> Row<'a, T> {
        let (sides, enter) = (self.sides(), self.entered());
        let mut row = Row::of(self.spans());
        (row.sides, row.enter) = (sides, enter);
        row
    }
}

/// ` WORD `: a tab when `on`, in `role` otherwise; the whole of it a click.
fn boxed<'a, T: Clone>(
    out: &mut Vec<Span<'a, T>>,
    label: String,
    (on, role, target): (bool, Role, T),
) {
    match on {
        true => out.extend(super::status::tab(label, (true, target))),
        false => {
            out.push(Span::sign(" ", role).on(target.clone()));
            out.push(Span::named(label, role).on(target.clone()));
            out.push(Span::sign(" ", role).on(target));
        }
    }
}

/// `[WORD]`, the word in `role`, the whole of it a click.
fn framed<'a, T: Clone>(out: &mut Vec<Span<'a, T>>, label: String, (role, target): (Role, T)) {
    out.push(Span::sign("[", Role::Accent).on(target.clone()));
    out.push(Span::named(label, role).on(target.clone()));
    out.push(Span::sign("]", Role::Accent).on(target));
}

/// `  [ACT]` after a state, a click.
fn acted<'a, T: Clone>(out: &mut Vec<Span<'a, T>>, act: Option<(&'static str, T)>) {
    if let Some((label, target)) = act {
        if !out.is_empty() {
            out.push(Span::gap(2));
        }
        framed(out, label.to_uppercase(), (Role::Accent, target));
    }
}

/// `[-] 30 [+]`, the step down only where it has one.
fn counted<'a, T: Clone>(out: &mut Vec<Span<'a, T>>, shown: String, (less, more): (Option<T>, T)) {
    if let Some(less) = less {
        framed(out, "-".into(), (Role::Muted, less));
        out.push(Span::gap(1));
    }
    out.push(Span::named(shown, Role::Text));
    out.push(Span::gap(1));
    framed(out, "+".into(), (Role::Muted, more));
}

/// The words typed, the hint while empty, as wide as a field.
fn typed<'a, T: Clone>(text: Typed<T>) -> Span<'a, T> {
    let (shown, role) = match (text.text.is_empty(), text.caret) {
        (true, None) => (text.hint.to_string(), Role::Ghost),
        _ => (masked(&text.text, text.secret), Role::Text),
    };
    let pad = TYPED.saturating_sub(super::width(&shown));
    Span::named(shown + &" ".repeat(pad), role).on(text.target)
}

/// `text`, a dot a character when `secret`.
fn masked(text: &str, secret: bool) -> String {
    match secret {
        true => "•".repeat(text.chars().count()),
        false => text.to_string(),
    }
}
