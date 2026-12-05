//! The split middle under the pointer: a press gives its half the keys, the hairline drags.

use crate::hit::{Hits, Target};
use crate::views::session::View;
use crate::{Held, Ui};

/// The half the point stands in, while the middle is split.
pub(crate) fn under(ui: &Ui, hits: &Hits, (x, y): (f32, f32)) -> Option<View> {
    let (first, second) = ui.session.order()?;
    [first, second].into_iter().find(|mode| {
        hits.rect_of(&Target::Half(*mode))
            .is_some_and(|rect| rect.contains(x, y))
    })
}

/// A press in the half without the keys gives it them.
pub(super) fn keyed(ui: &mut Ui, hits: &Hits, point: (f32, f32)) {
    if let Some(mode) = under(ui, hits, point).filter(|one| *one != ui.session.view) {
        ui.session.pick(mode);
    }
}

pub(super) fn takes(ui: &mut Ui) {
    ui.held = Some(Held::HalfRule);
}

/// The hairline follows the pointer, as a share of the two halves together.
pub(super) fn carried(ui: &mut Ui, hits: &Hits, (x, y): (f32, f32)) {
    let Some((first, second)) = ui.session.order() else {
        return;
    };
    let rect = |view: View| hits.rect_of(&Target::Half(view));
    let (Some(one), Some(two)) = (rect(first), rect(second)) else {
        return;
    };
    let beside = ui.session.halves.is_some_and(|one| one.beside);
    let share = match beside {
        true => (x - one.x) / (two.right() - one.x).max(1.0),
        false => (y - one.y) / (two.bottom() - one.y).max(1.0),
    };
    ui.session.drag_half(share);
}
