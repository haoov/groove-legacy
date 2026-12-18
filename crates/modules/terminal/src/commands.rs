//! What a marked shell tells: its prompt, its folder, its `KUBECONFIG`, and the commands whose
//! output goes to the agent.

use std::sync::Arc;
use std::time::{Duration, Instant};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;

use crate::marks::Mark;

/// The last lines of a command's output that a sent run keeps.
pub const KEPT: usize = 2000;

/// The lines a grid holds above the screen before it drops the oldest.
pub(crate) const HISTORY: usize = 10_000;

/// A command sent to the agent, once it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub line: String,
    /// Its last [`KEPT`] lines.
    pub output: Arc<str>,
    /// How many lines it printed in all.
    pub lines: usize,
    pub exit: Option<i32>,
}

/// What the shell told at its last prompt.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Told {
    pub cwd: Option<String>,
    /// Empty outside a repository.
    pub branch: Option<String>,
    /// The last command's exit code and how long it ran.
    pub last: Option<(Option<i32>, Duration)>,
}

/// A cell counted from the first line the grid holds, so it stays put as lines scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    line: usize,
    column: usize,
}

#[derive(Debug, Default)]
pub(crate) struct Commands {
    pub told: Told,
    pub kubeconfig: Option<String>,
    pub runs: u64,
    began: Option<Instant>,
    /// Where the prompt starts, while the shell waits on a line.
    prompt: Option<Spot>,
    input: Option<Spot>,
    /// Where the running command's output starts.
    output: Option<Spot>,
    /// The next command goes to the agent.
    tagged: bool,
    /// The running command goes to the agent: its line.
    sending: Option<String>,
    /// The lines the running command printed so far.
    newlines: usize,
    /// Sent commands that ended, not yet taken.
    pub sent: Vec<Run>,
}

impl Commands {
    pub fn mark<L: EventListener>(&mut self, mark: Mark, term: &mut Term<L>) {
        match mark {
            Mark::Prompt => (self.prompt, self.input) = (Some(spot(term)), None),
            Mark::Input => self.input = Some(spot(term)),
            Mark::Output => self.started(term),
            Mark::Done(exit) => self.ended(exit, term),
            Mark::Cwd(path) => self.told.cwd = Some(path),
            Mark::Branch(name) => self.told.branch = Some(name),
            Mark::Kubeconfig(value) => self.kubeconfig = Some(value),
            Mark::Send => self.tagged = true,
        }
    }

    pub fn running(&self) -> bool {
        self.output.is_some()
    }

    /// Bytes the shell printed, counted in lines while a command runs.
    pub fn printed(&mut self, bytes: &[u8]) {
        if self.running() {
            self.newlines += bytes.iter().filter(|one| **one == b'\n').count();
        }
    }

    /// The row in sight the prompt starts on, while the shell waits on a line.
    pub fn prompt_from<L: EventListener>(&self, term: &Term<L>) -> Option<usize> {
        let from = self.prompt.filter(|_| !self.running())?;
        let top = term.history_size() - term.grid().display_offset();
        let row = from.line.checked_sub(top)?;
        (row < term.screen_lines()).then_some(row)
    }

    /// The prompt's first line counted from the oldest kept, while the shell waits on a line.
    pub fn prompt_line<L: EventListener>(&self, term: &Term<L>) -> Option<usize> {
        let from = self.prompt.filter(|_| !self.running())?;
        let end = term.history_size() + term.screen_lines();
        (from.line < end).then_some(from.line)
    }

    fn started<L: EventListener>(&mut self, term: &Term<L>) {
        let at = spot(term);
        let line = self.input.take().map(|from| text(term, from, at));
        let line = line.unwrap_or_default().trim().to_string();
        self.sending = std::mem::take(&mut self.tagged).then_some(line);
        (self.prompt, self.output, self.newlines) = (None, Some(at), 0);
        self.began = Some(Instant::now());
    }

    fn ended<L: EventListener>(&mut self, exit: Option<i32>, term: &Term<L>) {
        let Some(from) = self.output.take() else {
            return;
        };
        let took = self.began.take().map(|at| at.elapsed());
        self.runs += 1;
        self.told.last = Some((exit, took.unwrap_or_default()));
        let Some(line) = self.sending.take() else {
            return;
        };
        let to = spot(term);
        let from = match term.history_size() >= HISTORY {
            true => from.line.min(to.line.saturating_sub(self.newlines)),
            false => from.line,
        };
        let output = text(
            term,
            Spot {
                line: from,
                column: 0,
            },
            to,
        );
        let lines: Vec<&str> = output.trim_end().lines().collect();
        self.sent.push(Run {
            line,
            lines: lines.len().max(self.newlines),
            output: Arc::from(lines[lines.len().saturating_sub(KEPT)..].join("\n")),
            exit,
        });
    }
}

fn spot<L: EventListener>(term: &Term<L>) -> Spot {
    let point = term.grid().cursor.point;
    let line = term.history_size() as i32 + point.line.0;
    Spot {
        line: line.max(0) as usize,
        column: point.column.0,
    }
}

/// The text from `from` up to the cell before `to`; past the scrollback it starts at the oldest line.
fn text<L: EventListener>(term: &Term<L>, from: Spot, to: Spot) -> String {
    if to <= from {
        return String::new();
    }
    let top = term.history_size() as i32;
    let row = |line: usize| Line((line as i32 - top).max(-top));
    let start = Point::new(row(from.line), Column(from.column));
    let end = match to.column {
        0 => Point::new(
            row(to.line) - 1usize,
            Column(term.columns().saturating_sub(1)),
        ),
        column => Point::new(row(to.line), Column(column - 1)),
    };
    if end < start {
        return String::new();
    }
    term.bounds_to_string(start, end)
}
