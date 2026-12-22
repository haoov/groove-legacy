//! The keys after `space`, the leader, heard in NORMAL everywhere.

use super::{ALL, Bare, Normal};
use crate::finder::Source;
use crate::input::Key;
use crate::keymap::Action as A;

use Normal::{Find, Run};

/// The groups under the leader, by the keys that open them.
pub const GROUPS: [(&str, &str); 8] = [
    (" ", "leader"),
    (" w", "panes"),
    (" t", "tabs"),
    (" s", "sessions"),
    (" f", "find"),
    (" e", "explorer"),
    ("mi", "inside"),
    ("ma", "around"),
];

const fn lead(prefix: &'static str, (key, label): (char, &'static str), act: Normal) -> Bare {
    Bare {
        prefix,
        key: Key::Char(key),
        ctrl: false,
        shown: "",
        label,
        group: "Leader",
        regions: ALL,
        act,
    }
}

pub const LEADER: [Bare; 36] = [
    lead(" ", ('b', "the board"), Run(A::Board)),
    lead(" ", (',', "settings"), Run(A::Settings)),
    lead(" ", ('a', "the agent's line"), Normal::Line(true)),
    lead(" ", ('d', "the drawer's terminal"), Normal::Shell),
    lead(
        " ",
        ('r', "the rail: show and focus, or hide"),
        Run(A::FocusRail),
    ),
    lead(
        " e",
        ('e', "the sidebar: show and focus, or hide"),
        Run(A::FocusSidebar),
    ),
    Bare {
        regions: &[],
        ..lead(" ", ('j', "jump to a label, later"), Normal::Listed)
    },
    lead(" w", ('h', "the pane to the left"), Run(A::HalfLeft)),
    lead(" w", ('j', "the pane below"), Run(A::HalfDown)),
    lead(" w", ('k', "the pane above"), Run(A::HalfUp)),
    lead(" w", ('l', "the pane to the right"), Run(A::HalfRight)),
    lead(" w", ('H', "swap to the left"), Run(A::SwapLeft)),
    lead(" w", ('J', "swap down"), Run(A::SwapDown)),
    lead(" w", ('K', "swap up"), Run(A::SwapUp)),
    lead(" w", ('L', "swap to the right"), Run(A::SwapRight)),
    lead(" w", ('s', "split under"), Run(A::SplitUnder)),
    lead(" w", ('v', "split beside"), Run(A::SplitBeside)),
    lead(" w", ('q', "close the pane"), Run(A::ClosePane)),
    lead(" w", ('r', "resize: hjkl, esc to end"), Normal::Resize),
    lead(" t", ('o', "OVERVIEW"), Run(A::Overview)),
    lead(" t", ('a', "AGENT"), Run(A::AgentTab)),
    lead(" t", ('c', "CHANGE"), Run(A::Diff)),
    lead(" t", ('k', "KUBERNETES"), Run(A::Resources)),
    lead(" s", ('n', "next session"), Run(A::NextSession)),
    lead(" s", ('p', "previous session"), Run(A::PreviousSession)),
    lead(" s", ('o', "new explorer"), Run(A::NewExplorer)),
    lead(" s", ('q', "close the session"), Run(A::CloseSession)),
    lead(" s", ('d', "delete the session"), Normal::Delete),
    lead(" f", ('f', "a file"), Find(Source::Files)),
    lead(" f", ('g', "grep"), Find(Source::Text)),
    lead(" f", ('c', "a commit"), Find(Source::Commits)),
    lead(" f", ('s', "a session"), Find(Source::Sessions)),
    lead(" f", ('w', "a worktree"), Find(Source::Worktrees)),
    lead(" f", ('n', "a namespace"), Find(Source::Cluster)),
    lead(" f", ('k', "a kind"), Find(Source::Kinds)),
    lead(" f", ('/', "the ? line"), Run(A::FindLine)),
];
