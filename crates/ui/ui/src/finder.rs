//! The `?` line's sources: files, text, commits, sessions, worktrees, clusters and kinds.

mod kube;
pub mod line;
mod recent;
mod rows;

pub use recent::{Recent, remember};
pub use rows::{Hit, Line, lines};

use groove_types::{SessionId, WorktreeId};

/// What the `?` line searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Source {
    #[default]
    Files,
    Text,
    Commits,
    Sessions,
    Worktrees,
    Cluster,
    Kinds,
}

impl Source {
    pub const ALL: [Source; 7] = [
        Source::Files,
        Source::Text,
        Source::Commits,
        Source::Sessions,
        Source::Worktrees,
        Source::Cluster,
        Source::Kinds,
    ];

    /// The word that names it on the `?` line.
    pub fn word(self) -> &'static str {
        match self {
            Source::Files => "file",
            Source::Text => "grep",
            Source::Commits => "commit",
            Source::Sessions => "session",
            Source::Worktrees => "worktree",
            Source::Cluster => "ns",
            Source::Kinds => "kind",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Source::Files => "a file of the worktree",
            Source::Text => "a line of its files",
            Source::Commits => "a commit of the branch",
            Source::Sessions => "a session, open or closed",
            Source::Worktrees => "a worktree of the session",
            Source::Cluster => "a cluster, then its namespace",
            Source::Kinds => "a kind the clusters serve",
        }
    }

    fn named(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.word() == word)
    }
}

/// What a pick asks of the window.
#[derive(Debug, Clone, PartialEq)]
pub enum Picked {
    File(String),
    /// A file opened at a line, counted from 1.
    At(String, u32),
    Commit(String),
    /// A context or a namespace chosen as the scope panel chose it.
    Scope(
        crate::views::session::resources::ScopeLine,
        crate::views::session::resources::How,
    ),
    /// A kind listed, by its choice's value.
    Kind(String),
    Session(SessionId),
    Worktree(SessionId, WorktreeId),
}
