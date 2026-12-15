//! What FORGE remembers between frames: the row the keys hold, its prose and its blocks laid out.

use crate::views::grid::{Counted, Said};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct ForgeUi {
    pub held: Option<super::grid::Held>,
    pub said: Said,
    pub counted: Counted<super::grid::Key>,
}
