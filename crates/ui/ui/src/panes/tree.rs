//! The tree itself: panes, and cuts holding two of them.

use groove_ui_kit::base::tokens::{HALF, HALF_LEAST as LEAST};

use crate::views::session::View;

/// A pane of the middle, or a cut holding two.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Pane {
    /// The pane with the keys, showing `SessionUi::view`.
    #[default]
    Keyed,
    Shows(View),
    Cut(Box<Cut>),
}

/// Two panes side by side or one over the other; `share` is the first one's.
#[derive(Debug, Clone, PartialEq)]
pub struct Cut {
    pub beside: bool,
    pub share: f32,
    pub first: Pane,
    pub second: Pane,
}

impl Pane {
    pub(super) fn cut(beside: bool, first: Pane, second: Pane) -> Pane {
        Pane::Cut(Box::new(Cut {
            beside,
            share: HALF,
            first,
            second,
        }))
    }

    /// Every view shown, first to last, `keyed` standing for the pane with the keys.
    pub fn views(&self, keyed: View) -> Vec<View> {
        match self {
            Pane::Keyed => vec![keyed],
            Pane::Shows(view) => vec![*view],
            Pane::Cut(cut) => {
                let mut all = cut.first.views(keyed);
                all.extend(cut.second.views(keyed));
                all
            }
        }
    }

    /// Whether the pane with the keys stands in this one.
    fn keyed(&self) -> bool {
        match self {
            Pane::Keyed => true,
            Pane::Shows(_) => false,
            Pane::Cut(cut) => cut.first.keyed() || cut.second.keyed(),
        }
    }

    /// The pane `leaf` becomes `with`; false when no pane is `leaf`.
    pub(super) fn replace(&mut self, leaf: &Pane, with: Pane) -> bool {
        if self == leaf {
            *self = with;
            return true;
        }
        match self {
            Pane::Cut(cut) => {
                cut.first.replace(leaf, with.clone()) || cut.second.replace(leaf, with)
            }
            _ => false,
        }
    }

    /// The leaves `a` and `b` trade places.
    pub(super) fn swap(&mut self, a: &Pane, b: &Pane) {
        if self == a || self == b {
            *self = if self == a { b.clone() } else { a.clone() };
            return;
        }
        if let Pane::Cut(cut) = self {
            cut.first.swap(a, b);
            cut.second.swap(a, b);
        }
    }

    /// The pane `leaf` taken out, the other pane of its cut standing in the cut's place.
    pub(super) fn remove(&mut self, leaf: &Pane) -> bool {
        let Pane::Cut(cut) = self else {
            return false;
        };
        let kept = match (&cut.first == leaf, &cut.second == leaf) {
            (true, _) => Some(std::mem::take(&mut cut.second)),
            (_, true) => Some(std::mem::take(&mut cut.first)),
            _ => None,
        };
        match kept {
            Some(one) => {
                *self = one;
                true
            }
            None => cut.first.remove(leaf) || cut.second.remove(leaf),
        }
    }

    /// The view nearest the pane with the keys inside its own cut.
    pub(super) fn beside_keyed(&self, keyed: View) -> Option<View> {
        let Pane::Cut(cut) = self else {
            return None;
        };
        if cut.first == Pane::Keyed {
            return cut.second.views(keyed).first().copied();
        }
        if cut.second == Pane::Keyed {
            return cut.first.views(keyed).last().copied();
        }
        cut.first
            .beside_keyed(keyed)
            .or_else(|| cut.second.beside_keyed(keyed))
    }

    /// The single pane cut with the pane with the keys, when the other side is not cut again.
    pub(super) fn leaf_beside_keyed(&self) -> Option<Pane> {
        let Pane::Cut(cut) = self else {
            return None;
        };
        let leaf = |one: &Pane| matches!(one, Pane::Shows(_)).then(|| one.clone());
        match (&cut.first, &cut.second) {
            (Pane::Keyed, other) | (other, Pane::Keyed) => leaf(other),
            _ => cut
                .first
                .leaf_beside_keyed()
                .or_else(|| cut.second.leaf_beside_keyed()),
        }
    }

    /// The innermost cut running `across` around the pane with the keys moves by `step`.
    pub(super) fn nudge(&mut self, across: bool, step: f32) -> bool {
        let Pane::Cut(cut) = self else {
            return false;
        };
        if cut.first.nudge(across, step) || cut.second.nudge(across, step) {
            return true;
        }
        let around = cut.first.keyed() || cut.second.keyed();
        if cut.beside != across || !around {
            return false;
        }
        cut.share = (cut.share + step).clamp(LEAST, 1.0 - LEAST);
        true
    }

    /// The cut `at`, counted first to last, takes `share`.
    pub(super) fn share_of(&mut self, at: usize, share: f32) {
        let mut seen = 0;
        self.each_cut(&mut |cut| {
            if seen == at {
                cut.share = share;
            }
            seen += 1;
        });
    }

    fn each_cut(&mut self, visit: &mut impl FnMut(&mut Cut)) {
        if let Pane::Cut(cut) = self {
            visit(cut);
            cut.first.each_cut(visit);
            cut.second.each_cut(visit);
        }
    }
}
