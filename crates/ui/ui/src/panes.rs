//! The middle as a tree of panes, each showing one view, and no view twice.

mod laid;
mod tree;

pub use laid::{UNIT, laid, toward};
pub use tree::Pane;

use groove_ui_kit::base::tokens::{HALF_LEAST as LEAST, HALF_STEP as STEP};

use crate::views::session::{Mode, SessionUi, View};

impl SessionUi {
    /// The view `mode`'s tab brings up: the one last shown in it, else its home.
    pub fn brought(&self, mode: Mode, offered: &[View]) -> Option<View> {
        let last = self.last[mode.at()].filter(|one| one.stands(offered));
        let home = Some(mode.home()).filter(|one| one.stands(offered));
        let first = mode.views().iter().copied().find(|one| one.stands(offered));
        last.or(home).or(first)
    }

    /// Every view the middle shows, first to last.
    pub fn shown(&self) -> Vec<View> {
        self.panes.views(self.view)
    }

    /// Whether the middle holds more than one pane.
    pub fn is_split(&self) -> bool {
        matches!(self.panes, Pane::Cut(_))
    }

    /// Whether a pane shows a view of `mode`.
    pub fn shows_mode(&self, mode: Mode) -> bool {
        self.shown().iter().any(|one| one.mode() == mode)
    }

    /// Whether a pane shows `view`.
    pub fn shows(&self, view: View) -> bool {
        self.shown().contains(&view)
    }

    /// The view the code surface draws for: the pane being drawn's, else the one with the keys.
    pub fn code_view(&self) -> View {
        self.drawn.get().unwrap_or(self.view)
    }

    /// A view picked: a pane showing it takes the keys; else the pane with the keys shows it,
    /// unless that pane shows an ask, which shows nothing else.
    pub fn pick(&mut self, view: View) {
        if self.view == View::Ask && !self.shows(view) {
            return;
        }
        if !matches!(view, View::Kubernetes(Some(_)) | View::Ask) {
            self.last[view.mode().at()] = Some(view);
        }
        if !self.keys_to(view) {
            self.view = view;
        }
    }

    /// The keys to the pane showing `view`; false when none does.
    fn keys_to(&mut self, view: View) -> bool {
        if view == self.view || !self.shows(view) {
            return view == self.view;
        }
        self.panes.replace(&Pane::Keyed, Pane::Shows(self.view));
        self.panes.replace(&Pane::Shows(view), Pane::Keyed);
        self.view = view;
        true
    }

    /// `alt+-` or `alt+|`: the pane with the keys cut in two, the new one on a view not shown.
    pub fn split(&mut self, beside: bool, offered: &[View]) {
        let shown = self.shown();
        let wanted = [View::Agent, View::Overview, View::Graphs];
        let other = wanted
            .into_iter()
            .chain(offered.iter().copied())
            .find(|one| offered.contains(one) && !shown.contains(one));
        let room = laid(&self.panes, self.view, UNIT, 0.0).rect_of(self.view);
        let wide = room.is_some_and(|one| if beside { one.w } else { one.h } >= 2.0 * LEAST);
        if let Some(other) = other.filter(|_| wide) {
            let cut = Pane::cut(beside, Pane::Keyed, Pane::Shows(other));
            self.panes.replace(&Pane::Keyed, cut);
        }
    }

    /// `alt+x`: the pane with the keys closes, its room and the keys to the pane beside it.
    pub fn close_pane(&mut self) {
        let Some(next) = self.panes.beside_keyed(self.view) else {
            return;
        };
        self.panes.remove(&Pane::Keyed);
        self.panes.replace(&Pane::Shows(next), Pane::Keyed);
        self.view = next;
    }

    /// The keys to the pane that way, `beside` saying across or up and down; false when none.
    pub fn step(&mut self, beside: bool, forward: bool) -> bool {
        let laid = laid(&self.panes, self.view, UNIT, 0.0);
        toward(&laid.panes, self.view, (beside, forward)).is_some_and(|view| self.keys_to(view))
    }

    /// `ctrl+alt+shift+hjkl`: the pane with the keys trades places with the nearest one that way.
    pub fn swap(&mut self, beside: bool, forward: bool) {
        let laid = laid(&self.panes, self.view, UNIT, 0.0);
        if let Some(other) = toward(&laid.panes, self.view, (beside, forward)) {
            self.panes.swap(&Pane::Keyed, &Pane::Shows(other));
        }
    }

    /// The keys from outside the middle to its pane on that edge.
    pub fn enter(&mut self, beside: bool, forward: bool) {
        let laid = laid(&self.panes, self.view, UNIT, 0.0);
        if let Some(view) = laid::edge(&laid.panes, (beside, forward)) {
            self.keys_to(view);
        }
    }

    /// `ctrl+alt+hjkl`: the nearest cut running that way moves; false when none does.
    pub fn nudge(&mut self, (across, forward): (bool, bool)) -> bool {
        let step = if forward { STEP } else { -STEP };
        self.panes.nudge(across, step)
    }

    /// `view` beside the pane with the keys, and the keys with it.
    pub fn beside(&mut self, view: View) {
        if self.shows(view) {
            return self.pick(view);
        }
        let kept = self.view;
        match self.panes.leaf_beside_keyed() {
            Some(leaf) => {
                self.panes.replace(&Pane::Keyed, Pane::Shows(kept));
                self.panes.replace(&leaf, Pane::Keyed);
            }
            None => {
                let cut = Pane::cut(true, Pane::Shows(kept), Pane::Keyed);
                self.panes.replace(&Pane::Keyed, cut);
            }
        }
        self.view = view;
    }

    /// `view` in a pane cut beside the one with the keys, which keeps them.
    pub fn opened_beside(&mut self, view: View) {
        if !self.shows(view) {
            let cut = Pane::cut(true, Pane::Keyed, Pane::Shows(view));
            self.panes.replace(&Pane::Keyed, cut);
        }
    }

    /// `view` closed: its pane goes; standing alone, `instead` takes its place.
    pub fn close_view(&mut self, view: View, instead: View) {
        match self.view == view {
            true if self.is_split() => self.close_pane(),
            true => self.pick(instead),
            false => {
                self.panes.remove(&Pane::Shows(view));
            }
        }
    }

    /// The cut `at`, counted first to last, dragged to `share` of its room.
    pub fn drag_cut(&mut self, at: usize, share: f32) {
        self.panes.share_of(at, share.clamp(LEAST, 1.0 - LEAST));
    }

    /// The panes whose views no longer stand go; a lone pane falls back to the Agent.
    pub(crate) fn kept_panes(&mut self, offered: &[View]) {
        for view in self.shown() {
            if view.stands(offered) {
                continue;
            }
            match view == self.view {
                true if self.is_split() => self.close_pane(),
                true => self.view = View::Agent,
                false => {
                    self.panes.remove(&Pane::Shows(view));
                }
            }
        }
    }
}
