//! The Preferences section's rows: counts that step up and down.

use groove_controllers::AppState;
use groove_controllers::config_service::Preference;
use groove_types::Preferences;

use super::{Row, Section, grouped};
use crate::hit::Target;
use crate::views::grid::Field;

pub(super) fn preferences(app: &AppState) -> Vec<Row> {
    let held = app.config.preferences();
    grouped("Forge poll", poll(&held))
}

/// A count stepped by `step`, never under `least`; `set` makes the preference of a value.
pub(super) fn count<T>(
    label: &'static str,
    words: &'static str,
    (at, step, least): (T, T, T),
    unit: &str,
    set: impl Fn(T) -> Preference,
) -> Row
where
    T: Copy
        + PartialOrd
        + std::ops::Add<Output = T>
        + std::ops::Sub<Output = T>
        + std::fmt::Display,
{
    let less = (at >= least + step).then(|| Target::SetPreference(set(at - step)));
    let value = Field::Count {
        shown: format!("{at} {unit}"),
        less,
        more: Target::SetPreference(set(at + step)),
    };
    Row::new(Section::Preferences, label, words, vec![value])
}

fn poll(held: &Preferences) -> Vec<Row> {
    let words = "forge poll mr ci";
    vec![
        count(
            "poll interval",
            words,
            (held.poll_interval_secs, 10, 10),
            "seconds",
            Preference::PollIntervalSecs,
        ),
        count(
            "stale after",
            words,
            (held.stale_after_secs, 60, 0),
            "seconds",
            Preference::StaleAfterSecs,
        ),
    ]
}
