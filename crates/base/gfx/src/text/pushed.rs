//! An icon put on a layer of the pass.

use glyphon::CustomGlyph;

use super::{IconArea, TextPass};
use crate::frame::IconDraw;

impl TextPass {
    pub fn push_icon(&mut self, layer: usize, draw: &IconDraw) {
        let glyph = CustomGlyph {
            id: draw.icon.glyph_id(draw.turn),
            left: draw.rect.x,
            top: draw.rect.y,
            width: draw.rect.w,
            height: draw.rect.h,
            color: Some(draw.color.glyphon()),
            snap_to_physical_pixel: true,
            metadata: 0,
        };
        self.icons[layer].push(IconArea {
            glyph: [glyph],
            clip: draw.clip,
        });
    }
}
