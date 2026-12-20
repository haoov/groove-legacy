//! What a NORMAL key does.

use groove_ui_kit::base::tokens::MIDDLE;
use groove_ui_kit::grid::motion::{Seek, Word};

/// Where `H M L` land and `zt zz zb` put the row held: the room's top, middle or foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Top,
    Middle,
    Foot,
}

impl Part {
    pub fn share(self) -> f32 {
        match self {
            Part::Top => 0.0,
            Part::Middle => MIDDLE,
            Part::Foot => 1.0,
        }
    }
}

/// Where `a`, `A` and `I` start typing on the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    After,
    LineEnd,
    FirstLetter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Normal {
    Down,
    Up,
    Left,
    Right,
    LineStart,
    /// `^`: the row's first letter.
    FirstLetter,
    LineEnd,
    Word(Word),
    /// `f t F T` pressed, waiting for the letter.
    Seeking(Seek),
    Sought(Seek, char),
    /// `H M L`: the row at that part of the room.
    Sight(Part),
    /// `zt zz zb`: the row held scrolled to that part of the room.
    Scroll(Part),
    /// `;`: the selection back to the cursor's cell.
    Collapse,
    /// Tab, or shift+Tab with `false`: a row's next tab, a table's next column.
    Field(bool),
    Top,
    Bottom,
    HalfDown,
    HalfUp,
    Insert,
    Append(Spot),
    /// The command line on the agent's line.
    Line,
    TurnBack,
    TurnOn,
    /// Fold or unfold the held row's fold.
    Fold,
    FoldOpen,
    FoldClose,
    Open,
    /// The held row shown or opened, the keys kept.
    Show,
    /// The held row opened in a pane below or beside.
    Below,
    Beside,
    Rename,
    /// The held session moved down or up its section.
    MoveDown,
    MoveUp,
    Copy,
    /// The held file's absolute path copied.
    CopyPath,
    /// The changed files as a tree or as a list.
    Listing,
    /// A row in a fold walks to its head; a head shuts.
    Out,
    /// The held row's menu: what a right click offers, then the row's own actions.
    Menu,
    Command,
    /// A chord's action, run from the leader.
    Run(crate::keymap::Action),
    /// The `?` line on one source.
    Find(crate::finder::Source),
    /// The session thrown away, as `session delete` does.
    Delete,
    /// RESIZE: the keys move the boundary of the pane that has them.
    Resize,
    /// An action of the held row, picked in its menu.
    Act(char),
    /// The region's own handler takes the key as it is.
    Own,
    /// Listed with the keys, run elsewhere.
    Listed,
    Search,
    Next,
    Previous,
}

/// Whether `act` reaches the whole window, whatever pane has the keys.
pub fn passes(act: Normal) -> bool {
    matches!(
        act,
        Normal::Run(_)
            | Normal::Find(_)
            | Normal::Command
            | Normal::Line
            | Normal::Delete
            | Normal::Resize
    )
}

/// What shift makes of `act`.
pub fn shifted(act: Normal) -> Normal {
    match act {
        Normal::Field(on) => Normal::Field(!on),
        act => act,
    }
}
