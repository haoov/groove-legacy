//! One object's cells in the list, each in the colour of what it says.

use std::borrow::Cow;
use std::ops::Range;

use groove_controllers::AppState;
use groove_types::{Health, ObjectRow, WatchKey};
use groove_ui_kit::base::style::Role;

use super::plan::{Plan, Reads};
use crate::views::grid::rule::cut_end;
use crate::views::grid::{Row, Span};
use crate::views::session::resources::health::colour;

/// A cell's text, its role, and the runs of it the search found.
pub(super) type Said<'a> = (Cow<'a, str>, Role, Vec<Range<usize>>);

/// One object's row: its cluster and namespace when the list spans several, then its cells.
pub(super) fn one<'a>(
    app: &AppState,
    (key, row): (&WatchKey, &'a ObjectRow),
    (plan, names): (&Plan, &[&str]),
) -> Vec<Said<'a>> {
    let mut cells = Vec::new();
    if plan.clusters {
        let hue = app.config.cluster(&key.context).map(|one| one.hue);
        let role = hue.map_or(Role::Faint, Role::Hue);
        cells.push((key.context.clone().into(), role, Vec::new()));
    }
    if plan.namespaces {
        let namespace = row.namespace.as_deref().unwrap_or_default();
        cells.push((namespace.into(), Role::Muted, Vec::new()));
    }
    let cell = |at: usize| row.cells.get(at).map(String::as_str).unwrap_or_default();
    let ended = plan.shown.iter().zip(&plan.reads).any(|(at, reads)| {
        *reads == Reads::Status && groove_types::status_health(cell(*at)) == Some(Health::Done)
    });
    for (place, (at, reads)) in plan.shown.iter().zip(&plan.reads).enumerate() {
        let text = cell(*at);
        let health = match reads {
            Reads::Status => groove_types::status_health(text),
            Reads::Ready if ended => Some(Health::Done),
            Reads::Ready => groove_types::ready_health(text),
            Reads::Plain | Reads::Time => None,
        };
        let role = match (place, health) {
            (0, _) => Role::Text,
            (_, Some(health)) => colour(health),
            _ => Role::Muted,
        };
        let lit = match place {
            0 => groove_types::spans(text, names),
            _ => Vec::new(),
        };
        cells.push((text.into(), role, lit));
    }
    cells
}

/// A cell cut to `cols`, the runs the search found in the accent.
pub(super) fn put<'a>(row: &mut Row<'a>, (text, role, lit): Said<'a>, cols: usize) {
    let shown: Cow<'a, str> = match text.chars().count() <= cols {
        true => text,
        false => cut_end(&text, cols).into(),
    };
    if lit.is_empty() {
        row.push(Span::thin(shown, role));
        return;
    }
    let chars: Vec<char> = shown.chars().collect();
    let mut at = 0;
    for run in lit.iter().filter(|one| one.end <= chars.len()) {
        let part = |range: Range<usize>| chars[range].iter().collect::<String>();
        if run.start > at {
            row.push(Span::thin(part(at..run.start), role));
        }
        row.push(Span::named(part(run.clone()), Role::Accent));
        at = run.end;
    }
    if at < chars.len() {
        row.push(Span::thin(chars[at..].iter().collect::<String>(), role));
    }
}
