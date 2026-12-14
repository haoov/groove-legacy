//! The session's parts: its bar of title and tabs, the middle under it with the terminals'
//! drawer at its foot, and the right sidebar.

use groove_gfx::{Edges, Rect};

use super::{Folds, Layout};
use crate::Ui;
use groove_ui_kit::base::tokens::Tokens;

impl Layout {
    /// The stage right of the rail cut into the bar, the middle, the drawer and the sidebar.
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
        self.top = Rect::new(stage.x, column.y, (column.x - sm - stage.x).max(0.0), bar);
        let right = match open {
            true => column.x - sm,
            false => column.right(),
        };
        let floor = column.bottom();
        let drawer = match (folds.manual, ui.session.terminals) {
            (true, _) => (ui.split.manual * tokens.scale).floor(),
            (false, true) => bar,
            (false, false) => 0.0,
        };
        let drawer = drawer.min((floor - self.top.bottom() - sm * 2.0).max(0.0));
        self.manual = Rect::new(stage.x, floor - drawer, (right - stage.x).max(0.0), drawer);
        self.band = match folds.manual && ui.prompting() {
            true => {
                crate::views::overlays::prompt::tall(tokens, (cell.0, cell.1, self.manual.w), ui)
                    .min((drawer - bar).max(0.0))
            }
            false => 0.0,
        };
        let y = self.top.bottom() + sm;
        let gap = if drawer > 0.0 { sm } else { 0.0 };
        let foot = self.manual.y - gap;
        let tall = (foot - y).max(0.0);
        self.agent = Rect::new(left, y, (right - left).max(0.0), tall);
        self
    }
}
