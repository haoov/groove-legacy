//! What NORMAL reads before an act: the count typed, the letter `f t F T` and `r` wait for.

use super::super::Key;
use crate::keymap::{Normal, normal};
use crate::keymode::Region;

/// What `f t F T` or `r` waiting in `pending` do with `letter`.
pub(super) fn lettered(region: Region, pending: &str, letter: char) -> Option<Normal> {
    let mut keys = pending.chars();
    let (Some(first), None) = (keys.next(), keys.next()) else {
        return None;
    };
    match normal(region, ("", Key::Char(first)), false)? {
        Normal::Seeking(seek) => Some(Normal::Sought(seek, letter)),
        Normal::Replacing => Some(Normal::Replaced(letter)),
        _ => None,
    }
}

/// Whether `act` waits for a letter.
pub(super) fn waits(act: Normal) -> bool {
    matches!(act, Normal::Seeking(_) | Normal::Replacing)
}

/// A digit added to the count; `0` only after another digit.
pub(super) fn counted(count: &mut Option<usize>, key: Key) -> bool {
    let Key::Char(digit @ '0'..='9') = key else {
        return false;
    };
    if digit == '0' && count.is_none() {
        return false;
    }
    let was = count.unwrap_or(0);
    *count = Some((was * 10 + digit as usize - '0' as usize).min(MOST));
    true
}

/// The highest count a motion takes.
const MOST: usize = 999;
