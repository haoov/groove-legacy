//! What NORMAL reads before an act: the count typed, the letter `f t F T` wait for.

use super::super::Key;
use crate::Ui;
use crate::keymap::{Normal, normal};
use crate::keymode::Region;

/// The seek that `f t F T` waiting for their letter stand for.
pub(super) fn seeking(region: Region, pending: &str) -> Option<groove_ui_kit::grid::motion::Seek> {
    let mut keys = pending.chars();
    let (Some(first), None) = (keys.next(), keys.next()) else {
        return None;
    };
    match normal(region, ("", Key::Char(first)), false)? {
        Normal::Seeking(seek) => Some(seek),
        _ => None,
    }
}

/// A digit added to the count; `0` only after another digit.
pub(super) fn counted(ui: &mut Ui, key: Key) -> bool {
    let Key::Char(digit @ '0'..='9') = key else {
        return false;
    };
    if digit == '0' && ui.count.is_none() {
        return false;
    }
    let was = ui.count.unwrap_or(0);
    ui.count = Some((was * 10 + digit as usize - '0' as usize).min(MOST));
    true
}

/// The highest count a motion takes.
const MOST: usize = 999;
