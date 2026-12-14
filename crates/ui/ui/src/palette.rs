//! Groove's commands: what the `:` line offers and runs, arguments asked one at a time.

mod actions;
mod entries;
mod flow;
pub mod line;
mod maintenance;
mod mr;

use groove_controllers::Command;

pub use actions::Act;
pub use entries::entries;
pub(crate) use flow::kind_choices;
pub use flow::{Action, CLONE, Flow, Prompt, kind_chosen};

/// What running an entry does: a command, arguments to ask first, Settings, or a window act.
#[derive(Debug, Clone, PartialEq)]
pub enum Run {
    Command(Command),
    Flow(Action),
    /// The Settings surface, which is the window's own and asks no command.
    Settings,
    Act(Act),
}

/// One command: what it says, what it runs, and the words that run it on the `:` line.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub label: String,
    pub run: Run,
    pub path: String,
}

impl Entry {
    fn command(path: impl Into<String>, label: impl Into<String>, command: Command) -> Self {
        Self::of(path, label, Run::Command(command))
    }

    fn flow(path: impl Into<String>, label: impl Into<String>, action: Action) -> Self {
        Self::of(path, label, Run::Flow(action))
    }

    fn of(path: impl Into<String>, label: impl Into<String>, run: Run) -> Self {
        Self {
            label: label.into(),
            run,
            path: path.into(),
        }
    }
}

/// What a run asks: commands to dispatch now, Settings opened, a window act.
#[derive(Debug, Default, PartialEq)]
pub struct Outcome {
    pub commands: Vec<Command>,
    pub settings: bool,
    pub act: Option<Act>,
}

/// The rows the query finds, the best fuzzy match first.
pub fn matching<T>(rows: Vec<T>, text: impl Fn(&T) -> String, query: &str) -> Vec<T> {
    groove_types::ranked(rows, text, query)
}
