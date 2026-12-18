//! An instant a span tells the age of, written when the row is painted.

use groove_types::Timestamp;

/// An instant whose age a span tells, written when the row is painted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Since {
    /// `3m`.
    Ago(Timestamp),
    /// How long since it: `1m 05s`.
    Lasted(Timestamp),
    /// `3m ago`, or `now`.
    Past(Timestamp),
    /// `2m05s`, as kubectl tells an age.
    Aged(Timestamp),
    /// `resets in 2h 05m`: the time left until it.
    Resets(Timestamp),
}

/// The cells an age as kubectl tells it takes at most.
pub(crate) const AGED: usize = 6;

/// The cells `11mo ago` takes, the longest a past instant tells.
pub(crate) const PAST: usize = 8;

impl Since {
    pub(crate) fn text(self, now: Timestamp) -> String {
        use groove_ui_kit::text::{ago, lasted, since};
        match self {
            Self::Ago(at) => ago(at.age_at(now)),
            Self::Lasted(at) => lasted(at.age_at(now)),
            Self::Past(at) => since(at.age_at(now)),
            Self::Aged(at) => groove_types::human_age(at.age_at(now).as_secs()),
            Self::Resets(at) => groove_types::chat::resets(at, now),
        }
    }

    /// When the text written at `now` next reads differently.
    pub(crate) fn turn(self, now: Timestamp) -> Timestamp {
        use groove_ui_kit::text::{ago_turn, lasted_turn};
        let left = match self {
            Self::Ago(at) | Self::Past(at) => ago_turn(at.age_at(now)).as_secs(),
            Self::Lasted(at) => lasted_turn(at.age_at(now)).as_secs(),
            Self::Aged(at) => groove_types::next_turn(at.age_at(now).as_secs()),
            Self::Resets(at) => now.age_at(at).as_secs() % 60 + 1,
        };
        Timestamp::new(now.seconds() + left as i64)
    }
}
