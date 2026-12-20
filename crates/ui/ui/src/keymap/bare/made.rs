//! The helpers the table of NORMAL keys is written with.

use super::{Bare, Normal};
use crate::input::Key;
use crate::keymode::Region::{self, Forge, Overview};

pub(super) const fn bare(
    (key, ctrl, shown): (Key, bool, &'static str),
    (label, group): (&'static str, &'static str),
    regions: &'static [Region],
    act: Normal,
) -> Bare {
    Bare {
        prefix: "",
        key,
        ctrl,
        shown,
        label,
        group,
        regions,
        act,
    }
}

/// `z` then `key`.
pub(super) const fn zed(
    (key, shown): (char, &'static str),
    label: &'static str,
    regions: &'static [Region],
    act: Normal,
) -> Bare {
    Bare {
        prefix: "z",
        ..bare(
            (Key::Char(key), false, shown),
            (label, "Fold"),
            regions,
            act,
        )
    }
}

pub(super) const fn act((key, shown): (char, &'static str), label: &'static str) -> Bare {
    bare(
        (Key::Char(key), false, shown),
        (label, "Act"),
        &[Forge],
        Normal::Act(key),
    )
}

pub(super) const fn planned((key, shown): (char, &'static str), label: &'static str) -> Bare {
    bare(
        (Key::Char(key), false, shown),
        (label, "Act"),
        &[Overview],
        Normal::Act(key),
    )
}

/// A key the row held in `regions` answers, listed under Open.
pub(super) const fn held(
    (key, shown): (char, &'static str),
    regions: &'static [Region],
    label: &'static str,
) -> Bare {
    bare(
        (Key::Char(key), false, shown),
        (label, "Open"),
        regions,
        Normal::Act(key),
    )
}
