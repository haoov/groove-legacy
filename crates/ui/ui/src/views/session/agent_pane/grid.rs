//! The conversation on a grid: every row one line high, every character one cell wide.

use groove_controllers::session_service::Open;
use groove_types::Timestamp;
use groove_types::chat::{Chat, Entry};

use super::proposed::Decided;
use super::rows::{Row as Block, blocks};
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{self as shared, Blocks, Fold, Row, key_of};

pub(crate) use crate::views::grid::{Said, Sight};

/// The conversation's blocks, and what lays their rows out.
pub(crate) struct Talk<'a> {
    pub shown: Vec<Block<'a>>,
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

/// What a block's rows need beyond the block.
pub(crate) struct Seen<'s> {
    pub open: &'s Open,
    pub opened: &'s [String],
    pub decided: Decided<'s>,
    pub said: &'s Said,
    pub cols: usize,
    pub now: Timestamp,
}

pub(super) type Out<'a, 's> = shared::Out<'a, 's, Seen<'a>>;

/// The conversation at `cols` characters: its blocks, then the messages waiting.
pub(crate) fn of<'a>(
    (chat, open): (Option<&'a Chat>, &'a Open),
    ui: &'a Ui,
    (cols, now): (usize, Timestamp),
) -> Grid<'a> {
    let mut shown = blocks(chat);
    let waiting = chat.map_or(&[][..], Chat::queued).iter();
    let waiting = waiting.chain(chat.map_or(&[][..], Chat::sent));
    for (at, text) in waiting.enumerate() {
        shown.push(Block::Queued {
            text,
            head: at == 0,
            from: at,
        });
    }
    let agent = &ui.agent;
    let seen = Seen {
        open,
        opened: &agent.opened,
        decided: Decided {
            typed: &agent.typed,
            dropped: &agent.dropped,
        },
        said: &agent.said,
        cols: cols.max(GUTTER + 1),
        now,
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
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.shown.len()
    }

    fn key(&self, at: usize) -> u64 {
        match self.shown[at] {
            Block::Entry { from, .. } | Block::Edits { from, .. } => key_of(("entry", from)),
            Block::Queued { from, .. } => key_of(("queued", from)),
        }
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let block = self.shown[at];
        let mut out = Out::new(&self.seen, (self.key(at), 0));
        out.fold = folds(block).map(|target| Fold {
            target,
            head: (out.head.0, usize::from(block.head())),
        });
        if block.head() {
            let (agent, at, waits) = match block {
                Block::Queued { .. } => (false, None, true),
                Block::Entry { entry, at, .. } => (!matches!(entry, Entry::You(_)), at, false),
                Block::Edits { .. } => (true, None, false),
            };
            let seen = (self.seen.cols, self.seen.now);
            out.push(super::parts::rule((agent, at, waits), seen));
        }
        match block {
            Block::Queued { text, .. } => super::entry::you(&mut out, text, false),
            Block::Edits { edits, .. } => super::edits::rows(&mut out, edits),
            Block::Entry { entry, at, .. } => super::entry::rows(&mut out, entry, at),
        }
        if at + 1 < self.shown.len() {
            out.rows.push(Row::blank());
        }
        out.rows
    }

    fn heads(&self, at: usize) -> bool {
        self.shown[at].head()
    }
}

/// What `space` opens or folds in the block: its steps, or the agent it sent.
fn folds(block: Block) -> Option<Target> {
    match block {
        Block::Entry {
            entry: Entry::Glance(glance),
            ..
        } => Some(Target::Commands(super::steps::key(glance))),
        Block::Entry {
            entry: Entry::Subagent(sub),
            ..
        } => Some(Target::Commands(sub.id.clone())),
        _ => None,
    }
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
