//! What the sidebar's bodies lay alike: a group's cap, a fact, a word, the faults, a close cross.

use std::borrow::Cow;

use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use crate::hit::Target;
use crate::views::grid::{Field, Row, Span};

/// The cells a fact's name takes before its value.
pub(crate) const NEAR: usize = 10;
/// The cells a tree's row stands in under its directory.
pub(crate) const INDENT: usize = 2;

/// `OPEN · 2`, or the word alone when nothing is counted.
pub(crate) fn cap<'a>(word: &str, count: usize) -> Row<'a> {
    let said = match count {
        0 => word.to_uppercase(),
        n => format!("{} · {n}", word.to_uppercase()),
    };
    Row::of(vec![Span::sign(said, Role::Ghost)])
}

/// Words alone on a row.
pub(crate) fn said<'a>(text: impl Into<Cow<'a, str>>, role: Role) -> Row<'a> {
    Row::of(vec![Span::thin(text, role)])
}

/// `STATE    opened`: the name in its column, the value as a field states it.
pub(crate) fn fact<'a>(name: &str, value: impl Into<Cow<'a, str>>, role: Role) -> Row<'a> {
    let mut row = Row::of(vec![Span::sign(name.to_uppercase(), Role::Ghost)]);
    row.to(NEAR);
    row.spans.extend(Field::state(value, role).spans());
    row
}

/// The errors and the warnings a file has, each mark before its count; a zero says nothing.
pub(crate) fn faults<'a>((errors, warnings): (u32, u32)) -> Vec<Span<'a>> {
    let tallied = [
        (Mark::Errors, errors, Role::Bad),
        (Mark::Warnings, warnings, Role::Warn),
    ];
    let mut out = Vec::new();
    for (mark, count, role) in tallied.into_iter().filter(|one| one.1 > 0) {
        out.extend([Span::icon(mark, role), Span::thin(count.to_string(), role)]);
        out.push(Span::gap(1));
    }
    out
}

/// The row's end under the pointer: its cross, which closes `close`.
pub(crate) fn closing(row: &mut Row, close: Target) {
    row.hovered = Some(vec![Span::icon(Mark::Close, Role::Faint).on(close)]);
}
