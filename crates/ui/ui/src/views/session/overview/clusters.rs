//! The overview's clusters: each context the session holds in its hue, its namespaces after it.

use groove_types::Hue;
use groove_ui_kit::base::style::Role;

use crate::views::grid::{Face, Row, Span};
use crate::views::session::resources::WHOLE_NAME;

/// The context in its hue, faint once Settings no longer knows it, then its namespaces.
pub(super) fn row<'a>((context, hue): (&str, Option<Hue>), held: &[Option<&str>]) -> Row<'a> {
    let role = hue.map_or(Role::Faint, Role::Hue);
    let mut row = Row::of(vec![Span::named(context.to_string(), role), Span::gap(1)]);
    for one in held {
        row.push(Span::gap(1));
        row.push(match one {
            Some(name) => Span::thin(name.to_string(), Role::Muted).face(Face::Code),
            None => Span::thin(WHOLE_NAME, Role::Faint),
        });
    }
    row
}
