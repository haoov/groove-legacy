//! What the user folds, and what an open panel takes from a folded neighbour.

use super::Layout;
use crate::Ui;
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::Tokens;

/// Every panel the user folds or opens, as the layout reads them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Folds {
    pub sessions: bool,
    /// The drawer drawn as tall as its rows, not as tall as its terminals stand.
    pub fit: bool,
}

/// The rows a terminal's screen uses: its output, then its prompt's while the shell waits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Used {
    pub output: usize,
    pub prompt: Option<usize>,
}

impl Folds {
    pub fn of(ui: &Ui) -> Self {
        Self {
            sessions: ui.rail.stowed,
            fit: true,
        }
    }
}

impl Layout {
    /// Where everything stands with the folds the user left.
    pub fn of(metrics: Metrics, ui: &Ui) -> Self {
        Self::folded(metrics, ui, Folds::of(ui))
    }

    /// As `of`, the drawer at its whole height: the grid its terminals stand in.
    pub fn full(metrics: Metrics, ui: &Ui) -> Self {
        let folds = Folds {
            fit: false,
            ..Folds::of(ui)
        };
        Self::folded(metrics, ui, folds)
    }

    /// The rail's panel folds to its head.
    pub(super) fn rail_folds(mut self, tokens: &Tokens, folds: Folds) -> Self {
        if folds.sessions {
            self.sessions.h = tokens.bar.min(self.sessions.h);
        }
        self
    }
}
