//! The window: the rail's two windows, the session's bar, its middle, its terminals and its sidebar.

use groove_gfx::{CellSize, Edges, Rect, Size};

use crate::Ui;
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Boxes, Node, Spec};

mod folds;
mod modes;
mod split;

pub use folds::Folds;
pub use split::{Edge, Split};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub window: Rect,
    /// The rail's place, its panel inside it.
    pub rail: Rect,
    /// The rail's panel: the sessions or the feed, a tab each.
    pub sessions: Rect,
    /// The session's middle, under its bar: the mode shown, across the rail's column too while
    /// both its windows are folded.
    pub agent: Rect,
    /// The session's sidebar at the window's right edge: its head alone while folded.
    pub sidebar: Rect,
    /// The command line at the middle's foot: its bar alone while folded.
    pub manual: Rect,
    /// The agent's line at the command line's foot, while it stands open.
    pub band: f32,
    /// The window but the rail: the session's ground.
    pub stage: Rect,
    /// The session's bar: its title and its tabs.
    pub top: Rect,
}

impl Layout {
    pub fn new(size: Size, tokens: &Tokens, split: Split) -> Self {
        let window = size.rect();
        let mut boxes = Boxes::new();
        let rail = rail(&mut boxes, tokens, split);
        let stage = boxes.leaf(Spec::default().grow(1.0));
        let root = boxes.row(Spec::default(), &[rail, stage]);
        boxes.place(root, window);
        let place = boxes.rect(rail);
        let sessions = place.pad(Edges::all(tokens.sm));
        let stage = boxes.rect(stage);
        let none = Rect::new(window.w, window.h, 0.0, 0.0);
        Self {
            window,
            sessions,
            rail: place,
            agent: none,
            sidebar: none,
            stage,
            manual: none,
            band: 0.0,
            top: none,
        }
    }

    /// Where everything stands with these folds.
    fn folded(metrics: Metrics, ui: &Ui, folds: Folds) -> Self {
        let tokens = metrics.tokens();
        let held = Self::new(metrics.size, &tokens, ui.split);
        held.rail_folds(&tokens, folds).moded(
            (&tokens, (metrics.cell.height, metrics.cell.width)),
            ui,
            folds,
        )
    }

    /// The command line's grids under its bar, over the agent's line: `count` side by side, a
    /// hairline between.
    pub fn shell_panes(&self, tokens: &Tokens, count: usize) -> Vec<Rect> {
        let mut body = self.manual;
        body.take_top(tokens.bar);
        body.take_bottom(self.band.min(body.h));
        let count = count.max(1);
        let rules = tokens.hairline * (count - 1) as f32;
        let wide = ((body.w - rules) / count as f32).floor();
        let mut panes: Vec<Rect> = (1..count)
            .map(|_| {
                let pane = body.take_left(wide);
                body.take_left(tokens.hairline);
                pane
            })
            .collect();
        panes.push(body);
        panes
    }
}

/// The rail's place: a column as wide as the user has dragged it.
fn rail(boxes: &mut Boxes, tokens: &Tokens, split: Split) -> Node {
    boxes.leaf(Spec::default().width((split.rail * tokens.scale).floor()))
}

/// The columns and rows a terminal holds in `rect`, its padding kept, at this cell size.
pub fn grid_in(rect: Rect, tokens: &Tokens, cell: CellSize) -> (u16, u16) {
    let pad = tokens.sm * 2.0;
    let cols = ((rect.w - pad) / cell.width).floor().max(1.0);
    let rows = ((rect.h - pad) / cell.height).floor().max(1.0);
    (cols as u16, rows as u16)
}

/// The cell of a grid that starts at `origin` the point stands on.
pub fn cell_at(origin: (f32, f32), cell: CellSize, point: (f32, f32)) -> (usize, usize) {
    let col = ((point.0 - origin.0) / cell.width).floor().max(0.0) as usize;
    let row = ((point.1 - origin.1) / cell.height).floor().max(0.0) as usize;
    (col, row)
}
