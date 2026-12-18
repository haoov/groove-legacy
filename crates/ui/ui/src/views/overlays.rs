//! What opens over every surface: the actions menu, the asking box and the command line's band.

pub mod actions;
pub mod asking;
pub mod keys;
pub mod prompt;

use groove_types::Revision;

use crate::views::grid::{Counted, Place};

/// Where the open menu's or popup's rows stand, and the popup's last change.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PopupGrid {
    pub place: Place,
    pub counted: Counted,
    pub asked: Revision,
}
