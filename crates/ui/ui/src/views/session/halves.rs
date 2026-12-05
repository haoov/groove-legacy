//! The middle cut in two: a second mode beside or under the one with the keys.

use groove_gfx::Rect;
use groove_ui_kit::layout::{Spec, column_in, row_in};

use super::{Mode, SessionUi};

use groove_ui_kit::base::tokens::{HALF, HALF_LEAST as LEAST, HALF_STEP as STEP};

/// The second mode, whether it stands beside or under, which half has the keys, and the
/// first half's share of the middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Halves {
    pub other: Mode,
    pub beside: bool,
    /// The mode with the keys stands first: on top, or at the left.
    pub first: bool,
    pub share: f32,
}

impl Mode {
    /// Whether it draws on the one code surface, which only one half can hold.
    pub fn codes(self) -> bool {
        matches!(self, Mode::Diff | Mode::Files | Mode::Kubernetes | Mode::Mr)
    }
}

/// Whether two modes can share the middle.
pub fn pairs(one: Mode, two: Mode) -> bool {
    one != two && !(one.codes() && two.codes())
}

impl SessionUi {
    /// Whether either half shows `mode`.
    pub fn shows(&self, mode: Mode) -> bool {
        self.mode == mode || self.halves.is_some_and(|one| one.other == mode)
    }

    /// The modes in the order they stand: top then bottom, or left then right.
    pub fn order(&self) -> Option<(Mode, Mode)> {
        let halves = self.halves?;
        Some(match halves.first {
            true => (self.mode, halves.other),
            false => (halves.other, self.mode),
        })
    }

    /// The mode the code surface draws for: the one with the keys, else the other half's.
    pub fn code_mode(&self) -> Mode {
        match self.halves {
            Some(one) if !self.mode.codes() && one.other.codes() => one.other,
            _ => self.mode,
        }
    }

    /// A tab picked: the other half's mode takes the keys; any other mode replaces the half
    /// with the keys, the split closing when the two cannot share the middle.
    pub fn pick(&mut self, mode: Mode) {
        match self.halves.as_mut() {
            Some(one) if one.other == mode => {
                (one.other, one.first) = (self.mode, !one.first);
            }
            Some(one) if !pairs(mode, one.other) => self.halves = None,
            _ => {}
        }
        self.mode = mode;
    }

    /// `alt+-` or `alt+|`: splits under or beside, turns a split the other way, or joins one
    /// already that way. A new half opens on the Agent, or the Overview when the Agent stands.
    pub fn split(&mut self, beside: bool, offered: &[Mode]) {
        match self.halves.as_mut() {
            Some(one) if one.beside == beside => self.halves = None,
            Some(one) => one.beside = beside,
            None => {
                let wanted = [Mode::Agent, Mode::Overview, Mode::Graphs];
                let other = wanted
                    .into_iter()
                    .find(|one| offered.contains(one) && pairs(self.mode, *one));
                self.halves = other.map(|other| Halves {
                    other,
                    beside,
                    first: true,
                    share: HALF,
                });
            }
        }
    }

    /// The keys to the half that way, `beside` saying across or up and down; false when
    /// there is no half that way.
    pub fn step_half(&mut self, beside: bool, forward: bool) -> bool {
        let Some(one) = self.halves.as_mut() else {
            return false;
        };
        if one.beside != beside || one.first != forward {
            return false;
        }
        (self.mode, one.other) = (one.other, self.mode);
        one.first = !one.first;
        true
    }

    /// `ctrl+alt+hjkl`: the hairline moves that way; false when it does not run that way.
    pub fn nudge_half(&mut self, (across, forward): (bool, bool)) -> bool {
        let Some(one) = self.halves.as_mut() else {
            return false;
        };
        if one.beside != across {
            return false;
        }
        let step = if forward { STEP } else { -STEP };
        one.share = (one.share + step).clamp(LEAST, 1.0 - LEAST);
        true
    }

    /// The hairline dragged to `share` of the middle.
    pub fn drag_half(&mut self, share: f32) {
        if let Some(one) = self.halves.as_mut() {
            one.share = share.clamp(LEAST, 1.0 - LEAST);
        }
    }
}

/// The first half, the hairline's room and the second half inside `middle`.
pub fn cut(middle: Rect, halves: &Halves, gap: f32) -> (Rect, Rect, Rect) {
    let first = Spec::fill().grow(halves.share);
    let second = Spec::fill().grow(1.0 - halves.share);
    let [one, rule, two] = match halves.beside {
        true => row_in(middle, [first, Spec::default().width(gap), second]),
        false => column_in(middle, [first, Spec::default().height(gap), second]),
    };
    (one, rule, two)
}
