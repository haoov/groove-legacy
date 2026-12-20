//! What a NORMAL key does.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Normal {
    Down,
    Up,
    Left,
    Right,
    LineStart,
    LineEnd,
    Top,
    Bottom,
    HalfDown,
    HalfUp,
    Insert,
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
