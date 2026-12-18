//! One value on a row: a toggle, a choice, a state, a count, a pick or words being typed.

use std::borrow::Cow;

use groove_ui_kit::base::style::Role;

use super::row::{Row, Span};
use crate::hit::Target;

/// One of a choice's options, in its role while not chosen.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Choice {
    pub label: String,
    pub role: Role,
    pub chosen: bool,
    pub target: Target,
}

impl Choice {
    pub(crate) fn new(label: String, chosen: bool, target: Target) -> Self {
        Self {
            label,
            role: Role::Faint,
            chosen,
            target,
        }
    }

    pub(crate) fn role(self, role: Role) -> Self {
        Self { role, ..self }
    }
}

/// Words being typed: the hint while empty, a dot a character when secret.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Typed {
    pub text: String,
    pub hint: &'static str,
    pub secret: bool,
    /// The characters before the caret, while it has the keys.
    pub caret: Option<usize>,
    pub target: Target,
}

/// The fewest cells a text field takes.
const TYPED: usize = 24;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Field<'a> {
    Toggle {
        label: String,
        on: bool,
        target: Target,
    },
    Choice(Vec<Choice>),
    /// A state in its role, and the act beside it.
    State {
        shown: Cow<'a, str>,
        role: Role,
        act: Option<(&'static str, Target)>,
    },
    /// A number between the step down, when it has one, and the step up.
    Count {
        shown: String,
        less: Option<Target>,
        more: Target,
    },
    /// A value as what picks another.
    Pick {
        shown: String,
        role: Role,
        target: Target,
    },
    Text(Typed),
}

impl<'a> Field<'a> {
    /// A state with no act.
    pub(crate) fn state(shown: impl Into<Cow<'a, str>>, role: Role) -> Self {
        Self::State {
            shown: shown.into(),
            role,
            act: None,
        }
    }

    /// An act alone.
    pub(crate) fn act(word: &'static str, target: Target) -> Self {
        Self::State {
            shown: Cow::Borrowed(""),
            role: Role::Faint,
            act: Some((word, target)),
        }
    }

    /// `ON` or `OFF`, either a click.
    pub(crate) fn switch(on: bool, target: Target) -> Self {
        let label = if on { "ON" } else { "OFF" };
        Self::Toggle {
            label: label.into(),
            on,
            target,
        }
    }

    /// What `h` and `l` press: a choice's neighbours, a count's steps.
    pub(crate) fn sides(&self) -> Option<[Target; 2]> {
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
    pub(crate) fn entered(&self) -> Option<Target> {
        match self {
            Field::Toggle { target, .. } | Field::Pick { target, .. } => Some(target.clone()),
            Field::State { act, .. } => act.as_ref().map(|(_, target)| target.clone()),
            Field::Count { more, .. } => Some(more.clone()),
            Field::Text(text) => Some(text.target.clone()),
            Field::Choice(_) => None,
        }
    }

    /// The caret's cell from the field's first, while it has the keys.
    pub(crate) fn caret(&self) -> Option<usize> {
        let Field::Text(text) = self else {
            return None;
        };
        let before: String = text.text.chars().take(text.caret?).collect();
        Some(super::width(&masked(&before, text.secret)))
    }

    pub(crate) fn spans(self) -> Vec<Span<'a>> {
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
    pub(crate) fn cell(self) -> Span<'a> {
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
    pub(crate) fn row(self) -> Row<'a> {
        let (sides, enter) = (self.sides(), self.entered());
        let mut row = Row::of(self.spans());
        (row.sides, row.enter) = (sides, enter);
        row
    }
}

/// `[WORD]` when `on`, ` WORD ` in `role` otherwise, the whole of it a click.
fn boxed<'a>(out: &mut Vec<Span<'a>>, label: String, (on, role, target): (bool, Role, Target)) {
    match on {
        true => framed(out, label, (Role::Text, target)),
        false => {
            out.push(Span::sign(" ", role).on(target.clone()));
            out.push(Span::named(label, role).on(target.clone()));
            out.push(Span::sign(" ", role).on(target));
        }
    }
}

/// `[WORD]`, the word in `role`, the whole of it a click.
fn framed<'a>(out: &mut Vec<Span<'a>>, label: String, (role, target): (Role, Target)) {
    out.push(Span::sign("[", Role::Accent).on(target.clone()));
    out.push(Span::named(label, role).on(target.clone()));
    out.push(Span::sign("]", Role::Accent).on(target));
}

/// `  [ACT]` after a state, a click.
fn acted<'a>(out: &mut Vec<Span<'a>>, act: Option<(&'static str, Target)>) {
    if let Some((label, target)) = act {
        if !out.is_empty() {
            out.push(Span::gap(2));
        }
        framed(out, label.to_uppercase(), (Role::Accent, target));
    }
}

/// `[-] 30 [+]`, the step down only where it has one.
fn counted<'a>(out: &mut Vec<Span<'a>>, shown: String, (less, more): (Option<Target>, Target)) {
    if let Some(less) = less {
        framed(out, "-".into(), (Role::Muted, less));
        out.push(Span::gap(1));
    }
    out.push(Span::named(shown, Role::Text));
    out.push(Span::gap(1));
    framed(out, "+".into(), (Role::Muted, more));
}

/// The words typed, the hint while empty, as wide as a field.
fn typed<'a>(text: Typed) -> Span<'a> {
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
