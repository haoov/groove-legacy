//! The session's parts: the middle, the command line at its foot, the sidebar.

use groove_gfx::{Edges, Rect};

use super::{Folds, Layout};
use crate::Ui;
use groove_ui_kit::base::tokens::{SHELL_LIST, Tokens};

impl Layout {
    /// The stage right of the rail cut into the middle, the drawer and the sidebar.
    pub(super) fn moded(
        mut self,
        (tokens, cell): (&Tokens, (f32, f32)),
        ui: &Ui,
        folds: Folds,
    ) -> Self {
        let (sm, bar) = (tokens.sm, tokens.bar);
        let (stage, window) = (self.stage, self.window);
        let side = (ui.split.sidebar * tokens.scale).floor().min(stage.w);
        // The sidebar's place at the window's right edge, its window inside as the rail's are.
        let place = Rect::new(window.right() - side, stage.y, side, stage.h);
        let column = place.pad(Edges::all(sm));
        let open = !ui.session.folded;
        let high = if open { column.h } else { bar.min(column.h) };
        self.sidebar = Rect::new(column.x, column.y, column.w, high);
        let left = match folds.sessions {
            true => self.sessions.x,
            false => stage.x,
        };
        let right = match open {
            true => column.x - sm,
            false => column.right(),
        };
        let (floor, wide) = (column.bottom(), (right - left).max(0.0));
        let reach = (ui.split.manual * tokens.scale).floor();
        self.reach = reach.min((floor - column.y - sm).max(0.0));
        self.list = match ui.session.tabs > 1 {
            true => (SHELL_LIST * tokens.scale).floor().min(wide),
            false => 0.0,
        };
        let beside = (wide - self.list).max(0.0);
        let band = match ui.prompting() {
            true => crate::views::overlays::prompt::tall(tokens, (cell.0, cell.1, beside), ui)
                .min((self.reach - bar).max(0.0)),
            false => 0.0,
        };
        let drawer = match folds.fit {
            true => fitted(tokens, (cell.0, band), ui).min(self.reach),
            false => self.reach,
        };
        self.manual = Rect::new(left, floor - drawer, wide, drawer);
        self.band = band;
        let tall = (self.manual.y - sm - column.y).max(0.0);
        self.agent = Rect::new(left, column.y, wide, tall);
        self
    }
}

/// The command line as tall as its head over its rows and the agent's line, or over its list.
fn fitted(tokens: &Tokens, (cell, band): (f32, f32), ui: &Ui) -> f32 {
    let tabs = ui.session.tabs;
    let rows = match (tabs, &ui.session.used) {
        (0, _) if band > 0.0 => 0.0,
        (0, _) => tokens.row + tokens.md * 2.0,
        (_, None) => f32::INFINITY,
        (_, Some(used)) => used
            .iter()
            .map(|one| crate::views::session::rows_tall(*one, (cell, tokens.sm)))
            .fold(0.0, f32::max),
    };
    let list = crate::views::session::list_tall(tokens, tabs);
    tokens.bar + (rows + band).max(list)
}
