//! What a NORMAL key does.

use crate::views::session::agent_pane::proposed::ProposedAct;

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
    Keys,
    /// The command line on the agent's line.
    Line,
    TurnBack,
    TurnOn,
    Fold,
    Open,
    Copy,
    /// The menu a right click on the held row opens.
    Menu,
    /// The held row opened in the other pane.
    Split,
    Proposal(ProposedAct),
    /// A key the row held on FORGE or the Overview answers.
    Act(char),
    /// The region's own handler takes the key as it is.
    Own,
    /// Listed in the keys popup, run elsewhere.
    Listed,
    Search,
    Next,
    Previous,
}
