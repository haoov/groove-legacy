//! The app's half of the draw context: its layout, and the hits the input reads.

use groove_gfx::Rect;
use groove_types::Timestamp;

use crate::hit::{Hits, Target};
use crate::layout::Layout;
use groove_ui_kit::base::ctx::App;

pub struct Drawn<'a> {
    pub layout: Layout,
    pub hits: &'a mut Hits,
    /// A feed line's entry, drawn over everything at the frame's end.
    pub tip: Option<crate::views::rail::Tip>,
}

impl App for Drawn<'_> {
    type Target = Target;

    fn hit(&mut self, rect: Rect, target: Target) {
        self.hits.push(rect, target);
    }

    fn turns(&mut self, at: Timestamp) {
        self.hits.turns(at);
    }
}

pub type Ctx<'a> = groove_ui_kit::base::ctx::Ctx<'a, Drawn<'a>>;
