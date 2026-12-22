//! What opens over every surface: the menu, the asking box, the command line's band, which-key.

pub mod actions;
pub mod asking;
pub mod prompt;
pub mod which;

use groove_types::Revision;

use crate::grid::{Counted, Place};

/// Where the open menu's or popup's rows stand, and the popup's last change.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PopupGrid {
    pub place: Place,
    pub counted: Counted,
    pub asked: Revision,
}
