//! A region's status line as one row on the grid, and the tabs and badge it holds.

use std::borrow::Cow;

use groove_gfx::{Edges, Rect};

use super::ink::Ink;
use super::paint::{grounded, painted};
use super::row::{Ground, Row, Span};
use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;

/// ` WORD `: the accent on its tint when chosen, faint and lit under the pointer otherwise.
pub fn tab<'a, T: Clone>(
    label: impl Into<Cow<'a, str>>,
    (chosen, target): (bool, T),
) -> [Span<'a, T>; 3] {
    let (role, ground) = match chosen {
        true => (Role::Accent, Ground::Chosen(Role::Accent)),
        false => (Role::Faint, Ground::Plain),
    };
    let side = || Span::sign(" ", role).ground(ground).on(target.clone());
    let spans = [
        side(),
        Span::named(label, role).ground(ground).on(target.clone()),
        side(),
    ];
    match chosen {
        true => spans,
        false => spans.map(Span::lit),
    }
}

/// ` NORMAL `: dark on its role's colour.
pub fn badge<T: Clone>(word: &str, role: Role) -> [Span<'_, T>; 3] {
    let on = Ground::Solid(role);
    let side = || Span::sign(" ", role).ground(on);
    [side(), Span::named(word, role).ground(on), side()]
}

/// The bar off the foot of `room`, tinted in `row`'s ground, with `row` on it; returns the bar.
pub fn status<A: App>(ctx: &mut Ctx<'_, A>, room: &mut Rect, mut row: Row<A::Target>) -> Rect {
    let bar = crate::widgets::status_line(ctx, room);
    grounded(ctx, bar, row.ground);
    let keyed = match row.ground {
        Ground::Tint(role) => Some(role),
        _ => None,
    };
    row.ground = Ground::Plain;
    for span in row.spans.iter_mut().chain(&mut row.end) {
        chosen(span, keyed);
    }
    let sm = ctx.tokens.sm;
    let badged = row
        .spans
        .first()
        .is_some_and(|one| matches!(one.ground, Ground::Solid(_)));
    let lead = if badged { 0.0 } else { sm };
    painted(ctx, (bar.pad(Edges::across(lead, sm)), bar), &row);
    bar
}

/// A chosen tab in the key mode's colour on the line with the keys, plain text elsewhere.
fn chosen<T>(span: &mut Span<'_, T>, keyed: Option<Role>) {
    if let Ground::Chosen(_) = span.ground {
        (span.ground, span.ink) = match keyed {
            Some(role) => (Ground::Chosen(role), Ink::Role(role)),
            None => (Ground::Plain, Ink::Role(Role::Text)),
        };
    }
}
