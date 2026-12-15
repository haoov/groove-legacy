//! One action as the keymap knows it, and the builders the table makes them with.

use super::{Action, Ring};

/// One action as the keymap knows it.
pub struct Spec {
    pub action: Action,
    /// What the config file keys its chords by.
    pub id: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub ring: Ring,
    pub defaults: &'static [&'static str],
}

pub(super) const fn spec(
    action: Action,
    (id, label, group): (&'static str, &'static str, &'static str),
    ring: Ring,
    defaults: &'static [&'static str],
) -> Spec {
    Spec {
        action,
        id,
        label,
        group,
        ring,
        defaults,
    }
}

/// An open file's or object's tab, while the middle has the keys.
pub(super) const fn opened(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Panes"), Ring::Code, chords)
}

/// An action on the focused pane's content, in the Code group.
pub(super) const fn code(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Code"), Ring::Code, chords)
}

pub(super) const fn general(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "General"), Ring::App, chords)
}

pub(super) const fn pane(
    action: Action,
    (id, label): (&'static str, &'static str),
    chords: &'static [&'static str],
) -> Spec {
    spec(action, (id, label, "Panes"), Ring::App, chords)
}
