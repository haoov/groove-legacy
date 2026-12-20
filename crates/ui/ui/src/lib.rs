//! The surfaces: `view` draws the state into a `Frame`, `input` turns keys and clicks into commands.

mod about;
mod columns;
mod components;
mod ctx;
mod editor;
pub mod finder;
mod grid;
mod hit;
pub mod input;
pub mod keymap;
mod keymode;
mod layout;
mod menu;
mod motion;
mod offsets;
pub mod palette;
mod panes;
mod render;
mod settle;
mod ui;
mod views;

#[cfg(test)]
mod tests;

pub use groove_ui_kit::base::ctx::Metrics;
pub use groove_ui_kit::base::mark::Mark;
pub use groove_ui_kit::base::style::Role;
pub use groove_ui_kit::base::tokens::{SPINNER_MS, Tokens};
pub use groove_ui_kit::widgets::Corner;
pub use groove_ui_kit::widgets::NEURON_MS;
pub use hit::{Cursor, Hits, Target};
pub use keymode::{KeyMode, Region};
pub use layout::{Edge, Split};
pub use menu::{Acted, Menu, Of, Offer, Shelled};
pub use motion::{MOTION_MS, Motion};
pub use render::{ages_due, drew_change, fires, frame_commands, spins, view};
pub use ui::{AgentUi, Asking, Click, Grid, Held, Overlay, Ui};
pub use views::board::BoardUi;
pub use views::rail::RailUi;
pub use views::session::{NameFor, Naming, SessionUi, View};

/// Which pane the keyboard belongs to.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Rail,
    /// The middle: what its view shows takes the keys.
    #[default]
    Middle,
    /// The command line: its input takes the keys, the terminal or a line.
    Drawer,
    Sidebar,
}

impl Focus {
    pub fn in_middle(self) -> bool {
        self == Focus::Middle
    }
}

/// A boundary under the pointer: which one, and where the pointer took hold of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    pub edge: Edge,
    /// The pointer's distance from the boundary when it was grabbed, in logical pixels.
    pub offset: f32,
}
