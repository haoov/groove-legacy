//! Where the conversation's grid stood in the last frame, for the keys to walk it.

use groove_gfx::Rect;

#[derive(Debug, Default)]
pub struct Laid {
    /// Where the column's rows show on the screen.
    pub room: Rect,
    /// How many characters a row holds.
    pub cols: usize,
}
