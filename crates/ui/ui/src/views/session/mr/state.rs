//! What FORGE remembers between frames: where its pane stands, its prose and its blocks laid out.

use crate::views::grid::{Counted, Place, Said};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ForgeUi {
    pub place: Place,
    pub said: Said,
    pub counted: Counted<super::grid::Key>,
}
