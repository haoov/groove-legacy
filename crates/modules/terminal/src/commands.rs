//! The commands a marked shell ran: each line, its folder, what it printed and how it ended.

use std::sync::Arc;
use std::time::{Duration, Instant};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::Term;
use groove_types::Timestamp;

use crate::marks::Mark;

/// The last lines of a command's output that its run keeps.
pub const KEPT: usize = 2000;

/// One command the shell ran; `exit` and `took` stay empty while it runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub line: String,
    pub cwd: Option<String>,
    /// Its last [`KEPT`] lines.
    pub output: Arc<str>,
    /// How many lines it printed in all.
    pub lines: usize,
    pub exit: Option<i32>,
    pub started: Timestamp,
    pub took: Option<Duration>,
}

/// A cell counted from the first line the grid holds, so it stays put as lines scroll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    line: usize,
    column: usize,
}

#[derive(Debug, Default)]
pub(crate) struct Commands {
    pub runs: Vec<Run>,
    pub cwd: Option<String>,
    pub kubeconfig: Option<String>,
    input: Option<Spot>,
    output: Option<(Spot, Instant)>,
    /// The lines the running command printed so far.
    newlines: usize,
}

impl Commands {
    pub fn mark<L: EventListener>(&mut self, mark: Mark, term: &mut Term<L>) {
        match mark {
            Mark::Prompt => self.input = None,
            Mark::Input => self.input = Some(spot(term)),
            Mark::Output => self.started(term),
            Mark::Done(exit) => self.ended(exit, term),
            Mark::Cwd(path) => self.cwd = Some(path),
            Mark::Kubeconfig(value) => self.kubeconfig = Some(value),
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

    /// Where the running command's output starts in sight, once a screen has scrolled past it.
    pub fn live_from<L: EventListener>(&self, term: &Term<L>) -> Option<usize> {
        let (from, _) = self.output?;
        Some(from.line.saturating_sub(term.history_size()))
    }

    /// The scrollback cleared, then where the output starts marked.
    fn started<L: EventListener>(&mut self, term: &mut Term<L>) {
        let line = self.input.take().map(|from| text(term, from, spot(term)));
        term.grid_mut().clear_history();
        let at = spot(term);
        self.runs.push(Run {
            line: line.unwrap_or_default().trim().to_string(),
            cwd: self.cwd.clone(),
            output: Arc::from(""),
            lines: 0,
            exit: None,
            started: Timestamp::now(),
            took: None,
        });
        self.output = Some((at, Instant::now()));
        self.newlines = 0;
    }

    fn ended<L: EventListener>(&mut self, exit: Option<i32>, term: &Term<L>) {
        let Some((from, since)) = self.output.take() else {
            return;
        };
        let output = text(term, from, spot(term));
        let output = output.trim_end();
        if let Some(run) = self.runs.last_mut() {
            let lines: Vec<&str> = output.lines().collect();
            run.lines = lines.len().max(self.newlines);
            run.output = Arc::from(lines[lines.len().saturating_sub(KEPT)..].join("\n"));
            run.exit = exit;
            run.took = Some(since.elapsed());
        }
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
