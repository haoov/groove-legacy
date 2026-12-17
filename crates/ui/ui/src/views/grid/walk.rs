//! The keys that move the row held: a row, half the room, the ends, the next block's head.

use std::ops::Range;

use super::Sight;
use crate::keymap::Normal;

/// The row `act` holds and the scroll that shows it; `None` when it does not move.
pub(crate) fn walked(
    act: Normal,
    sight: Sight,
    heads: impl FnOnce() -> Vec<usize>,
    (now, scroll): (Option<usize>, f32),
) -> Option<(usize, f32)> {
    let last = sight.rows.checked_sub(1)?;
    let down = matches!(act, Normal::Down | Normal::HalfDown | Normal::TurnOn);
    Some(match act {
        Normal::Down | Normal::Up => {
            let to = stepped(now, (sight.seen(scroll), sight.foot), last, down);
            (to, sight.showing(to, scroll))
        }
        Normal::HalfDown | Normal::HalfUp => {
            let seen = (sight.seen(scroll), sight.foot);
            let from = now.unwrap_or_else(|| stepped(None, seen, last, true));
            halved(sight, (from, scroll), last, down)
        }
        Normal::Top => (0, sight.extent()),
        Normal::Bottom => (last, 0.0),
        Normal::TurnBack | Normal::TurnOn => {
            let from = now.unwrap_or(last);
            match turned(&heads(), from, down) {
                Some(to) => (to, sight.topped(to)),
                None => (from, scroll),
            }
        }
        _ => return None,
    })
}

/// The row under or over the one held; when none is, the last in sight, or the first unless `foot`.
fn stepped(
    now: Option<usize>,
    (seen, foot): (Range<usize>, bool),
    last: usize,
    down: bool,
) -> usize {
    match now {
        None if foot => seen.end.saturating_sub(1).min(last),
        None => seen.start.min(last),
        Some(at) if down => (at + 1).min(last),
        Some(at) => at.saturating_sub(1),
    }
}

/// Half the room on: the row held moves as far as the column, which keeps it in sight.
fn halved(sight: Sight, (from, scroll): (usize, f32), last: usize, down: bool) -> (usize, f32) {
    let half = ((sight.room / sight.line / 2.0).floor() as usize).max(1);
    let (to, scroll) = match down {
        true => ((from + half).min(last), scroll - half as f32 * sight.line),
        false => (from.saturating_sub(half), scroll + half as f32 * sight.line),
    };
    (to, sight.showing(to, scroll.clamp(0.0, sight.extent())))
}

/// The head after the row `now`, or the one it stands under or before.
fn turned(heads: &[usize], now: usize, on: bool) -> Option<usize> {
    match on {
        true => heads.iter().copied().find(|at| *at > now),
        false => Some(
            heads
                .iter()
                .rev()
                .copied()
                .find(|at| *at < now)
                .unwrap_or(0),
        ),
    }
}
