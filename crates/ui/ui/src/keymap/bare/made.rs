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
        key,
        ctrl,
        shown,
        label,
        group,
        regions,
        act,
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
