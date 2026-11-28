//! What a header sort reads of each row: a column's text, and its value when it has one.

use groove_controllers::AppState;
use groove_types::{Priority, Timestamp};

use super::columns::{kind, project, said, source, state};
use super::rows::Item;

/// One cell as a sort reads it: its text in lower case, and its number or age in seconds.
pub type Key = (String, Option<f64>);

fn text(text: &str) -> Key {
    (text.to_lowercase(), None)
}

fn value(value: f64) -> Key {
    (String::new(), Some(value))
}

fn age(at: Timestamp, now: Timestamp) -> Key {
    value(at.age_at(now).as_secs() as f64)
}

/// Row `item`'s cell under column `at`.
pub fn key(app: &AppState, item: &Item<'_>, at: usize, now: Timestamp) -> Key {
    match (item, at) {
        (Item::Live(one), 0) => text(kind(app, one)),
        (Item::Live(one), 1) => text(&one.session.title),
        (Item::Live(one), 2) => value(one.repos as f64),
        (Item::Live(one), 3) => value(one.worktrees.len() as f64),
        (Item::Live(one), 4) => text(&state(app, one).0),
        (Item::Live(one), _) => age(one.opened, now),
        (Item::Next(_, place), 0) => value(*place as f64),
        (Item::Next(one, _), 1) => text(&one.title),
        (Item::Next(one, _), 2) => rank(one.priority),
        (Item::Next(one, _), 3) => (String::new(), one.estimate.map(f64::from)),
        (Item::Next(one, _), _) => text(&source(one)),
        (Item::Review(mr), 0) => text(&mr.title),
        (Item::Review(mr), 1) => text(&project(mr)),
        (Item::Review(mr), 2) => text(&mr.author),
        (Item::Review(mr), 3) => text(said(mr).0),
        (Item::Review(mr), _) => age(mr.updated_at, now),
    }
}

/// A priority by its level, the highest first; none after every level.
fn rank(priority: Option<Priority>) -> Key {
    let level: u8 = match priority {
        Some(Priority::High) => 1,
        Some(Priority::Medium) => 2,
        Some(Priority::Low) => 3,
        None => 4,
    };
    value(f64::from(level))
}
