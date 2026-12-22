//! Where the panes stand in the middle, and which one stands next to another.

use groove_gfx::Rect;
use groove_ui_kit::layout::{Spec, column_in, row_in};

use super::Pane;
use crate::views::session::View;

/// The middle as a square of side one, for moves that only compare places.
pub const UNIT: Rect = Rect::new(0.0, 0.0, 1.0, 1.0);

/// Each pane's view and room; each cut's number, direction, rule and views.
#[derive(Debug, Default)]
pub struct Laid {
    pub panes: Vec<(View, Rect)>,
    pub rules: Vec<(usize, bool, Rect, Vec<View>)>,
}

impl Laid {
    pub fn rect_of(&self, view: View) -> Option<Rect> {
        self.panes
            .iter()
            .find(|(one, _)| *one == view)
            .map(|(_, rect)| *rect)
    }
}

/// The tree laid out in `middle`, `gap` between the two panes of a cut.
pub fn laid(pane: &Pane, keyed: View, middle: Rect, gap: f32) -> Laid {
    let mut out = Laid::default();
    lay(pane, keyed, (middle, gap), &mut out);
    out
}

fn lay(pane: &Pane, keyed: View, (room, gap): (Rect, f32), out: &mut Laid) {
    match pane {
        Pane::Keyed => out.panes.push((keyed, room)),
        Pane::Shows(view) => out.panes.push((*view, room)),
        Pane::Cut(cut) => {
            let first = Spec::fill().grow(cut.share);
            let second = Spec::fill().grow(1.0 - cut.share);
            let [one, rule, two] = match cut.beside {
                true => row_in(room, [first, Spec::default().width(gap), second]),
                false => column_in(room, [first, Spec::default().height(gap), second]),
            };
            let at = out.rules.len();
            out.rules.push((at, cut.beside, rule, pane.views(keyed)));
            lay(&cut.first, keyed, (one, gap), out);
            lay(&cut.second, keyed, (two, gap), out);
        }
    }
}

/// The pane nearest `from` that way: across when `beside`, forward right or down.
pub fn toward(panes: &[(View, Rect)], from: View, (beside, forward): (bool, bool)) -> Option<View> {
    let (_, here) = panes.iter().find(|(one, _)| *one == from)?;
    let ahead = |rect: &Rect| match (beside, forward) {
        (true, true) => rect.x - here.right(),
        (true, false) => here.x - rect.right(),
        (false, true) => rect.y - here.bottom(),
        (false, false) => here.y - rect.bottom(),
    };
    let along = |rect: &Rect| match beside {
        true => overlap((rect.y, rect.bottom()), (here.y, here.bottom())),
        false => overlap((rect.x, rect.right()), (here.x, here.right())),
    };
    panes
        .iter()
        .filter(|(one, rect)| *one != from && ahead(rect) >= -1e-4 && along(rect) > 1e-4)
        .min_by(|a, b| {
            let near = ahead(&a.1).total_cmp(&ahead(&b.1));
            near.then(along(&b.1).total_cmp(&along(&a.1)))
        })
        .map(|(one, _)| *one)
}

/// The pane on the middle's edge a move that way enters by.
pub(super) fn edge(panes: &[(View, Rect)], (beside, forward): (bool, bool)) -> Option<View> {
    let key = |rect: &Rect| match (beside, forward) {
        (true, true) => (rect.x, rect.y),
        (true, false) => (-rect.right(), rect.y),
        (false, true) => (rect.y, rect.x),
        (false, false) => (-rect.bottom(), rect.x),
    };
    panes
        .iter()
        .min_by(|a, b| {
            let (one, two) = (key(&a.1), key(&b.1));
            one.0.total_cmp(&two.0).then(one.1.total_cmp(&two.1))
        })
        .map(|(one, _)| *one)
}

fn overlap((a0, a1): (f32, f32), (b0, b1): (f32, f32)) -> f32 {
    (a1.min(b1) - a0.max(b0)).max(0.0)
}
