//! The conversation on a grid: every row one line high, every character one cell wide.

use groove_types::Timestamp;
use groove_types::chat::{Chat, Edit, Entry, Glance, Proposed, Subagent, Tool};

use super::attached::Chip;
use super::proposed::{Decided, Stands};
use super::rows::{Row, blocks, written};
use crate::Ui;

use crate::views::grid::{self as shared, Blocks};
pub(crate) use crate::views::grid::{Held, Rows, Said, Sight};

/// What one row of the grid shows.
#[derive(Debug, Clone)]
pub(crate) enum Line<'a> {
    Blank,
    /// `── you · 4m ───`: who opens the turn, and when; `waits` for a message not yet read.
    Rule {
        agent: bool,
        at: Option<Timestamp>,
        waits: bool,
    },
    You {
        text: String,
        first: bool,
        sent: bool,
    },
    Chip(Chip),
    /// The agent's words: their rows, and which of them.
    Said(Rows, usize),
    Steps(&'a Glance, bool),
    /// One row of a step: its kind's column as wide as `kinds`, then a piece of its target.
    Step {
        glance: &'a Glance,
        at: usize,
        piece: String,
        first: bool,
        kinds: usize,
    },
    Printed(&'a str, bool),
    Edits(&'a [Entry]),
    File(&'a Edit),
    Sent(&'a Subagent, bool),
    Tally(&'a Glance),
    Answer(String),
    Failed(&'a str, Option<Timestamp>),
    Told(String),
    Interrupted(Option<Timestamp>),
    Tool(&'a Tool),
    Proposal(&'a Proposed, Stands, Part),
}

/// Which row of a proposed command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Part {
    Head,
    Line(String),
    Reason(String),
    Acts,
}

/// The conversation's blocks, and what lays their rows out.
pub(crate) struct Talk<'a> {
    pub shown: Vec<Row<'a>>,
    seen: Seen<'a>,
}

pub(crate) type Grid<'a> = shared::Grid<Talk<'a>>;

/// The conversation's revision, the width, and what is open, typed and dropped.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    revision: u64,
    cols: usize,
    opened: Vec<String>,
    typed: Vec<String>,
    dropped: Vec<String>,
}

/// The cells the gutter's mark and its space take.
pub(crate) const GUTTER: usize = 2;

/// The conversation at `cols` characters: its blocks, then the messages waiting.
pub(crate) fn of<'a>(chat: Option<&'a Chat>, ui: &'a Ui, cols: usize) -> Grid<'a> {
    let mut shown = blocks(chat);
    let waiting = chat.map_or(&[][..], Chat::queued).iter();
    let waiting = waiting.chain(chat.map_or(&[][..], Chat::sent));
    for (at, text) in waiting.enumerate() {
        shown.push(Row::Queued {
            text,
            head: at == 0,
        });
    }
    let agent = &ui.agent;
    let seen = Seen {
        opened: &agent.opened,
        decided: Decided {
            typed: &agent.typed,
            dropped: &agent.dropped,
        },
        said: &agent.said,
        cols: cols.max(GUTTER + 1),
    };
    let key = Key {
        revision: chat.map_or(0, Chat::revision),
        cols: seen.cols,
        opened: agent.opened.clone(),
        typed: agent.typed.clone(),
        dropped: agent.dropped.clone(),
    };
    let talk = Talk { shown, seen };
    let starts = agent.counted.of(key, || shared::count(&talk));
    shared::Grid::new(talk, starts)
}

impl<'a> Blocks for Talk<'a> {
    type Line = Line<'a>;

    fn count(&self) -> usize {
        self.shown.len()
    }

    fn lines(&self, at: usize) -> Vec<Line<'a>> {
        let mut rows = lines(self.shown[at], &self.seen);
        if at + 1 < self.shown.len() {
            rows.push(Line::Blank);
        }
        rows
    }

    fn heads(&self, at: usize) -> bool {
        self.shown[at].head()
    }
}

/// What a block's rows need beyond the block.
pub(crate) struct Seen<'s> {
    pub opened: &'s [String],
    pub decided: Decided<'s>,
    pub said: &'s Said,
    pub cols: usize,
}

/// A block's rows, its turn's rule first.
fn lines<'a>(block: Row<'a>, seen: &Seen) -> Vec<Line<'a>> {
    let mut out = Vec::new();
    let (agent, at, waits) = match block {
        Row::Queued { .. } => (false, None, true),
        Row::Entry { entry, at, .. } => (!matches!(entry, Entry::You(_)), at, false),
        Row::Edits { .. } => (true, None, false),
    };
    if block.head() {
        out.push(Line::Rule { agent, at, waits });
    }
    let (entry, at) = match block {
        Row::Queued { text, .. } => return [out, you(text, false, seen.cols)].concat(),
        Row::Edits { edits, .. } => return [out, edited(edits)].concat(),
        Row::Entry { entry, at, .. } => (entry, at),
    };
    out.extend(entry_lines(entry, at, seen));
    out
}

fn entry_lines<'a>(entry: &'a Entry, at: Option<Timestamp>, seen: &Seen) -> Vec<Line<'a>> {
    let cols = seen.cols;
    match entry {
        Entry::You(text) => you(text, true, cols),
        Entry::Said(text) => {
            let rows = seen.said.of(text, cols);
            (0..rows.len())
                .map(|at| Line::Said(rows.clone(), at))
                .collect()
        }
        Entry::Glance(glance) => super::steps::lines(glance, seen),
        Entry::Edit(_) => edited(std::slice::from_ref(entry)),
        Entry::Subagent(sub) => super::subagent::lines(sub, seen),
        Entry::Failed(text) => failed(text, at, cols),
        Entry::Proposed(one) => super::proposed::lines(one, seen),
        Entry::Tool(tool) => vec![Line::Tool(tool)],
        Entry::Interrupted => vec![Line::Interrupted(at)],
    }
}

/// The user's command chips, then their words after the gutter's `›`.
fn you<'a>(text: &str, sent: bool, cols: usize) -> Vec<Line<'a>> {
    let (chips, text) = super::attached::parsed(text);
    let mut out: Vec<Line> = chips.into_iter().map(Line::Chip).collect();
    if text.trim().is_empty() {
        return out;
    }
    let pieces = wrap(text, cols - GUTTER);
    out.extend(pieces.into_iter().enumerate().map(|(at, text)| Line::You {
        text,
        first: at == 0,
        sent,
    }));
    out
}

fn edited(edits: &[Entry]) -> Vec<Line<'_>> {
    let files = written(edits).map(Line::File);
    std::iter::once(Line::Edits(edits)).chain(files).collect()
}

/// What went wrong: its first line as the title, the rest under it.
fn failed(text: &str, at: Option<Timestamp>, cols: usize) -> Vec<Line<'_>> {
    let (title, rest) = text.split_once('\n').unwrap_or((text, ""));
    let title = title.trim_end_matches([':', '.']);
    let rest = wrap(rest.trim(), cols - GUTTER).into_iter().map(Line::Told);
    std::iter::once(Line::Failed(title, at))
        .chain(rest)
        .collect()
}

/// `text` broken into rows of at most `cols` characters, after a space where one fits.
pub(crate) fn wrap(text: &str, cols: usize) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let pieces = crate::views::session::diff::wrap::pieces(text, cols.max(1));
    pieces
        .into_iter()
        .map(|(line, start, end)| lines[line].chars().skip(start).take(end - start).collect())
        .map(|one: String| one.trim_end().to_string())
        .collect()
}

impl Line<'_> {
    /// What `y` copies of the row.
    pub(crate) fn text(&self) -> String {
        match self {
            Line::Rule { agent: true, .. } => "── agent".into(),
            Line::Rule { .. } => "── you".into(),
            Line::You { text, .. } | Line::Answer(text) | Line::Told(text) => text.clone(),
            Line::Chip(chip) => format!("$ {}", chip.line),
            Line::Said(rows, at) => rows[*at]
                .spans
                .iter()
                .map(|one| one.text.as_str())
                .collect(),
            Line::Step { piece, .. } => piece.clone(),
            Line::Printed(text, _) | Line::Failed(text, _) => text.to_string(),
            Line::File(edit) => edit.path.clone(),
            Line::Sent(sub, _) => format!("{} · {}", sub.kind, sub.task),
            Line::Tool(tool) => tool.name.clone(),
            Line::Proposal(_, _, Part::Line(text) | Part::Reason(text)) => text.clone(),
            Line::Proposal(one, ..) => one.line.clone(),
            _ => String::new(),
        }
    }
}
