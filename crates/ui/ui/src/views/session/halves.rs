//! The middle cut in two panes, each a view: a second beside or under the one with the keys.

use groove_gfx::Rect;
use groove_ui_kit::layout::{Spec, column_in, row_in};

use super::{Mode, SessionUi, View};

use groove_ui_kit::base::tokens::{HALF, HALF_LEAST as LEAST, HALF_STEP as STEP};

/// The second pane's view, whether it stands beside or under, which half has the keys, and the
/// first half's share of the middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Halves {
    pub other: View,
    pub beside: bool,
    /// The pane with the keys stands first: on top, or at the left.
    pub first: bool,
    pub share: f32,
}

impl View {
    /// Whether it draws on the one code surface, which only one half can hold.
    pub fn codes(self) -> bool {
        matches!(
            self,
            View::Diff | View::Files | View::Kubernetes(_) | View::Job
        )
    }
}

impl SessionUi {
    /// The view `mode`'s tab brings up: the one last shown in it, else its home.
    pub fn brought(&self, mode: Mode, offered: &[View]) -> Option<View> {
        let last = self.last[mode.at()].filter(|one| one.stands(offered));
        let home = Some(mode.home()).filter(|one| one.stands(offered));
        let first = mode.views().iter().copied().find(|one| one.stands(offered));
        last.or(home).or(first)
    }

    /// Whether either half shows a view of `mode`.
    pub fn shows_mode(&self, mode: super::Mode) -> bool {
        self.view.mode() == mode || self.halves.is_some_and(|one| one.other.mode() == mode)
    }

    /// Whether either half shows `view`.
    pub fn shows(&self, view: View) -> bool {
        self.view == view || self.halves.is_some_and(|one| one.other == view)
    }

    /// The views in the order they stand: top then bottom, or left then right.
    pub fn order(&self) -> Option<(View, View)> {
        let halves = self.halves?;
        Some(match halves.first {
            true => (self.view, halves.other),
            false => (halves.other, self.view),
        })
    }

    /// The view the code surface draws for: the pane being drawn's, else the one with the keys,
    /// else the other half's.
    pub fn code_view(&self) -> View {
        if let Some(drawn) = self.drawn.get() {
            return drawn;
        }
        match self.halves {
            Some(one) if !self.view.codes() && one.other.codes() => one.other,
            _ => self.view,
        }
    }

    /// A view picked: the other half's takes the keys; any other replaces the half with them.
    pub fn pick(&mut self, view: View) {
        if let Some(one) = self.halves.as_mut().filter(|one| one.other == view) {
            (one.other, one.first) = (self.view, !one.first);
        }
        if !matches!(view, View::Kubernetes(Some(_))) {
            self.last[view.mode().at()] = Some(view);
        }
        self.view = view;
    }

    /// `alt+-` or `alt+|`: splits under or beside, turns a split the other way, or joins one
    /// already that way. A new half opens on the Agent, or the Overview when the Agent stands.
    pub fn split(&mut self, beside: bool, offered: &[View]) {
        match self.halves.as_mut() {
            Some(one) if one.beside == beside => self.halves = None,
            Some(one) => one.beside = beside,
            None => {
                let wanted = [View::Agent, View::Overview, View::Graphs];
                let other = wanted
                    .into_iter()
                    .find(|one| offered.contains(one) && *one != self.view);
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
        (self.view, one.other) = (one.other, self.view);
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

    /// `view` in the other half and the keys with it: the split opened beside when there is none.
    pub fn beside(&mut self, view: View) {
        if self.view == view || self.halves.is_some_and(|one| one.other == view) {
            return self.pick(view);
        }
        let kept = self.view;
        let halves = match self.halves {
            Some(one) => Halves {
                other: kept,
                first: !one.first,
                ..one
            },
            None => Halves {
                other: kept,
                beside: true,
                first: false,
                share: HALF,
            },
        };
        self.halves = Some(halves);
        self.view = view;
    }

    /// `view` closed: its half goes and the other takes the middle; alone, `instead` stands.
    pub fn close_view(&mut self, view: View, instead: View) {
        match self.halves {
            Some(one) if self.view == view => (self.view, self.halves) = (one.other, None),
            Some(one) if one.other == view => self.halves = None,
            _ if self.view == view => self.pick(instead),
            _ => {}
        }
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
