//! Each list's columns, and the cells one row of it shows.

use groove_types::{Priority, ReviewMr, Task, TaskKey};

use super::List;
use super::rows::Item;
use crate::columns::Widths;
use crate::views::grid::{Since, Span, Table};
use groove_ui_kit::base::style::Role;

/// Each list's labels and widths, in the order its rows' cells come.
/// Each list's labels and its columns' cells; none fills what is left.
fn named(list: List) -> &'static [(&'static str, Option<usize>)] {
    match list {
        List::Next => &[
            ("#", Some(2)),
            ("TICKET", None),
            ("PRIORITY", Some(6)),
            ("SIZE", Some(3)),
            ("SOURCE", Some(11)),
        ],
        List::Review => &[
            ("TITLE", None),
            ("PROJECT", Some(17)),
            ("AUTHOR", Some(6)),
            ("REVIEWERS", Some(7)),
            ("UPDATED", Some(4)),
        ],
    }
}

/// The label of a list's column `at`.
pub fn label(list: List, at: usize) -> Option<&'static str> {
    named(list).get(at).map(|(label, _)| *label)
}

/// The list's columns across `cols`, each as wide as `dragged` holds it, else its own width.
pub(crate) fn table(list: List, dragged: Option<&Widths>, cols: usize) -> Table {
    let named = named(list);
    let labels = named.iter().map(|(label, _)| label.to_string()).collect();
    let widest = named
        .iter()
        .map(|(_, wide)| wide.unwrap_or_default())
        .collect();
    let fill = named
        .iter()
        .position(|(_, wide)| wide.is_none())
        .unwrap_or(0);
    Table::fitted((labels, widest), (fill, dragged), (0, cols))
}

/// One row's cells.
pub(crate) fn cells(item: Item<'_>) -> Vec<Span<'_>> {
    match item {
        Item::Next(task, place) => next(task, place),
        Item::Review(mr) => review(mr),
    }
}

/// The priority's word in its level's colour.
pub(super) fn worth(task: &Task) -> (&'static str, Role) {
    match task.priority {
        Some(Priority::High) => ("high", Role::Bad),
        Some(Priority::Medium) => ("medium", Role::Warn),
        Some(Priority::Low) => ("low", Role::Ok),
        None => ("", Role::Faint),
    }
}

/// `acme/groove!7`.
pub(super) fn project(mr: &ReviewMr) -> String {
    format!("{}{}{}", mr.project, mr.forge.sigil(), mr.iid)
}

/// The reviewers' word in its colour.
pub(super) fn said(mr: &ReviewMr) -> (&'static str, Role) {
    match mr.review {
        Some(review) => crate::components::review_said(review),
        None => ("", Role::Faint),
    }
}

fn next(task: &Task, place: usize) -> Vec<Span<'_>> {
    let (worth, role) = worth(task);
    let size = task.estimate.map(|hours| format!("{hours}h"));
    vec![
        Span::thin(place.to_string(), Role::Ghost),
        Span::thin(task.title.as_str(), Role::Text),
        Span::thin(worth, role),
        Span::thin(size.unwrap_or_default(), Role::Faint),
        Span::thin(source(task), Role::Faint),
    ]
}

/// `github #155`, or the source's name alone.
pub(super) fn source(task: &Task) -> String {
    let name = task.provider.as_str();
    match TaskKey::parse(&task.external_id) {
        Ok(TaskKey::Github { number, .. }) => format!("{name} #{number}"),
        _ => name.to_string(),
    }
}

fn review(mr: &ReviewMr) -> Vec<Span<'_>> {
    let (said, role) = said(mr);
    vec![
        Span::thin(mr.title.as_str(), Role::Text),
        Span::thin(project(mr), Role::Faint),
        Span::thin(mr.author.as_str(), Role::Faint),
        Span::thin(said, role),
        Span::since(Since::Ago(mr.updated_at), Role::Ghost),
    ]
}
