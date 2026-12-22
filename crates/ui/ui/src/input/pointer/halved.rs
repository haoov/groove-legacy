//! The split middle under the pointer: a press gives its pane the keys, a hairline drags.

use groove_gfx::Rect;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::panes::{UNIT, laid};
use crate::views::session::View;

/// The pane the point stands in, while the middle is split.
pub(crate) fn under(ui: &Ui, hits: &Hits, (x, y): (f32, f32)) -> Option<View> {
    if !ui.session.is_split() {
        return None;
    }
    ui.session.shown().into_iter().find(|view| {
        hits.rect_of(&Target::Half(*view))
            .is_some_and(|rect| rect.contains(x, y))
    })
}

/// A press in a pane without the keys gives it them.
pub(super) fn keyed(ui: &mut Ui, hits: &Hits, point: (f32, f32)) {
    if let Some(view) = under(ui, hits, point).filter(|one| *one != ui.session.view) {
        ui.session.pick(view);
    }
}

/// The hairline of cut `at` follows the pointer, as a share of the room its panes hold.
pub(super) fn carried(ui: &mut Ui, hits: &Hits, (at, beside): (usize, bool), (x, y): (f32, f32)) {
    let laid = laid(&ui.session.panes, ui.session.view, UNIT, 0.0);
    let Some((.., views)) = laid.rules.into_iter().find(|(one, ..)| *one == at) else {
        return;
    };
    let rects = views
        .iter()
        .filter_map(|view| hits.rect_of(&Target::Half(*view)));
    let Some(room) = rects.reduce(around) else {
        return;
    };
    let share = match beside {
        true => (x - room.x) / room.w.max(1.0),
        false => (y - room.y) / room.h.max(1.0),
    };
    ui.session.drag_cut(at, share);
}

fn around(one: Rect, two: Rect) -> Rect {
    let (x, y) = (one.x.min(two.x), one.y.min(two.y));
    Rect::new(
        x,
        y,
        one.right().max(two.right()) - x,
        one.bottom().max(two.bottom()) - y,
    )
}
