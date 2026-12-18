//! What the pointer says over a target, and what answers the agent's ask.

use super::{Cursor, Target};
use crate::views::session::graphs::ChartHit;

impl Target {
    /// What the pointer says over it: a row is a pointer, and these are not.
    pub(in crate::hit) fn cursor(&self) -> Cursor {
        match self {
            Target::Finding | Target::Code | Target::Prompt => Cursor::Text,
            Target::Agent
            | Target::Chat
            | Target::Shell(_)
            | Target::Pinned
            | Target::Overview
            | Target::Listing => Cursor::Default,
            Target::Map | Target::PaneRule(_, false) => Cursor::RowResize,
            Target::PaneRule(_, true) => Cursor::ColResize,
            Target::Half(_) => Cursor::Default,
            Target::ResourceEdge(_) | Target::BoardEdge(_) => Cursor::ColResize,
            Target::Chart(ChartHit::Grab(_)) => Cursor::Grab,
            Target::Chart(ChartHit::Size(_)) => Cursor::Resize,
            Target::Chart(ChartHit::Grid) => Cursor::Default,
            Target::Split(edge) => match edge.upright() {
                true => Cursor::ColResize,
                false => Cursor::RowResize,
            },
            _ => Cursor::Pointer,
        }
    }
}

/// What answers a headless agent's ask: leave to run the tool, a refusal, or one option of its question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answering {
    Allow,
    Refuse,
    Pick(String),
    /// The question before, its pick undone.
    Back,
}

/// Which of the header's pickers was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picks {
    Repo,
    Branch,
    /// The scope's contexts, and its namespaces.
    Contexts,
    Namespaces,
}
