//! Each list's columns, and the cells one row of it shows.

use groove_controllers::AppState;
use groove_controllers::session_service::Living;
use groove_types::{Priority, ReviewMr, Task, TaskKey, Timestamp};

use super::List;
use super::rows::Item;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::ago;
use groove_ui_kit::widgets::{Cell, Column, Shown, Width};

use crate::columns::Widths;

/// A column whose header sorts the list and whose edge drags its width, as wide as dragged.
fn column(
    (at, label): (usize, &'static str),
    width: Width<'static>,
    dragged: Option<&Widths>,
) -> Column<'static, Target> {
    let width = match dragged.and_then(|one| one.get(label)) {
        Some(wide) => Width::Fixed(*wide),
        None => width,
    };
    Column {
        label,
        width,
        end: false,
        sort: Some(Target::BoardSort(at)),
        edge: Some(Target::BoardEdge(at)),
    }
}

/// Each list's labels and widths, in the order its rows' cells come.
fn named(list: List) -> &'static [(&'static str, Width<'static>)] {
    match list {
        List::Live => &[
            ("kind", Width::Fit("EXPLORER")),
            ("title", Width::Fill),
            ("repos", Width::Fit("00")),
            ("worktrees", Width::Fit("00")),
            ("agent", Width::Fit("asks you")),
            ("opened", Width::Fit("00mo")),
        ],
        List::Next => &[
            ("#", Width::Fit("00")),
            ("ticket", Width::Fill),
            ("priority", Width::Fit("medium")),
            ("size", Width::Fit("00h")),
            ("source", Width::Fit("github #0000")),
        ],
        List::Review => &[
            ("title", Width::Fill),
            ("project", Width::Fit("project-name !000")),
            ("author", Width::Fit("author")),
            ("reviewers", Width::Fit("changes")),
            ("updated", Width::Fit("00mo")),
        ],
    }
}

/// The label of a list's column `at`.
pub fn label(list: List, at: usize) -> Option<&'static str> {
    named(list).get(at).map(|(label, _)| *label)
}

/// The list's columns, each as wide as `dragged` holds it, else its own width.
pub fn of(list: List, dragged: Option<&Widths>) -> Vec<Column<'static, Target>> {
    let columns = named(list).iter().enumerate();
    let column = |(at, (label, width)): (usize, &(&'static str, Width<'static>))| {
        column((at, label), *width, dragged)
    };
    columns.map(column).collect()
}

/// One row's cells, its place in the list as what a click on it aims at.
pub fn shown<'a>(app: &AppState, item: Item<'a>, at: usize, now: Timestamp) -> Shown<'a, Target> {
    let cells = match item {
        Item::Live(living) => live(app, living, now),
        Item::Next(task, place) => next(task, place),
        Item::Review(mr) => review(mr, now),
    };
    Shown::row(cells).target(Target::BoardRow(at))
}

/// `TASK`, `EXPLORER` or `REVIEW`.
pub(super) fn kind(app: &AppState, living: &Living) -> &'static str {
    match crate::about::of(app, &living.session) {
        crate::about::About::Task => "TASK",
        crate::about::About::Explorer => "EXPLORER",
        crate::about::About::Review(_) => "REVIEW",
    }
}

/// The agent's state in its colour, or `closed` for a session not open.
pub(super) fn state(app: &AppState, living: &Living) -> (String, Role) {
    match app.session.get(&living.session.id) {
        Some(open) => crate::views::rail::state_of(app, open),
        None => ("closed".to_string(), Role::Ghost),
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

fn live<'a>(app: &AppState, living: &'a Living, now: Timestamp) -> Vec<Cell<'a>> {
    let (state, role) = state(app, living);
    vec![
        Cell::tab(kind(app, living), Role::Ghost),
        Cell::label(living.session.title.as_str(), Role::Text),
        Cell::small(living.repos.to_string(), Role::Faint),
        Cell::small(living.worktrees.len().to_string(), Role::Faint),
        Cell::small(state, role),
        Cell::small(ago(living.opened.age_at(now)), Role::Ghost),
    ]
}

fn next(task: &Task, place: usize) -> Vec<Cell<'_>> {
    let (worth, role) = worth(task);
    let size = task.estimate.map(|hours| format!("{hours}h"));
    vec![
        Cell::small(place.to_string(), Role::Ghost),
        Cell::label(task.title.as_str(), Role::Text),
        Cell::small(worth, role),
        Cell::small(size.unwrap_or_default(), Role::Faint),
        Cell::tab(source(task), Role::Faint),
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

fn review(mr: &ReviewMr, now: Timestamp) -> Vec<Cell<'_>> {
    let (said, role) = said(mr);
    vec![
        Cell::label(mr.title.as_str(), Role::Text),
        Cell::tab(project(mr), Role::Faint),
        Cell::small(mr.author.as_str(), Role::Faint),
        Cell::small(said, role),
        Cell::small(ago(mr.updated_at.age_at(now)), Role::Ghost),
    ]
}
