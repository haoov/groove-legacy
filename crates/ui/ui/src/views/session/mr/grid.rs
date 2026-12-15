//! The MR on a grid: every row one line high, every character one cell wide.

use groove_controllers::delivery_service::Snapshot;
use groove_types::{Finding, MrNote, MrThread, ReviewDraft, Timestamp};
use groove_ui_kit::base::style::Role;

use std::collections::BTreeSet;

use groove_controllers::AppState;

use super::Shown;
use super::activity::Item;
use super::activity::head::Head;
use crate::Ui;
use crate::views::grid::{self as shared, Blocks, Rows, Said};
use crate::views::session::agent_pane::grid::wrap;
use crate::views::session::{Drafted, Noting};

mod activity;
mod acts;
mod review;

pub(crate) use acts::{acts, owned};

pub use crate::views::grid::Held;

/// The cells a section's rows stand in from its rule.
pub(crate) const INSET: usize = 2;
/// The cells the activity's mark and its space take.
pub(crate) const MARK: usize = 2;

/// What one row of the grid shows.
#[derive(Clone)]
pub(crate) enum Line<'a> {
    Blank,
    /// `▾ MR · !156 ──── OPENED`: a section's rule, what it holds at its end.
    Section(Section<'a>),
    Title(String),
    Words(String, Role),
    /// Markdown's row `at`, in `role`, its first cell `inset` cells in.
    Prose(Rows, usize, Role, usize),
    /// `■ who did what on what`, when at the right.
    Head(Head, Timestamp),
    Commit(&'a str, &'a str),
    /// `┊` before a thread's replies.
    Fold,
    /// `└ who replied · when`.
    Reply(&'a MrNote),
    Resolved,
    /// The keys its owner answers, each a click.
    Acts,
    /// Line `at` of the box being typed, `inset` cells in.
    Typing(&'a Noting, usize, usize),
    Sub(String),
    Finding(&'a Finding),
    /// `drafted by the agent · 5m · not posted`.
    Drafted(Timestamp),
}

/// A section's rule.
#[derive(Clone, Copy)]
pub(crate) enum Section<'a> {
    Mr(&'a Snapshot, bool),
    Review(Option<&'a ReviewDraft>, bool),
    /// Open, what it shows, how many threads wait, whether FIX stands.
    Activity(bool, Shown, usize, bool),
}

/// What a row's keys act on.
#[derive(Clone, Copy)]
pub(crate) enum Owner<'a> {
    Nothing,
    Section,
    /// A thread, and which of its notes.
    Thread(&'a MrThread, usize),
    Commit(&'a str),
    Says,
    Finding(usize, &'a Finding),
    Review(Option<&'a ReviewDraft>),
}

pub(crate) struct Row<'a> {
    pub line: Line<'a>,
    pub owner: Owner<'a>,
    /// Whether the activity's `│` runs down its gutter.
    pub bar: bool,
}

/// What lays out its own rows: a section, a finding, the draft's keys, an activity item.
#[derive(Clone, Copy)]
pub(crate) enum Block<'a> {
    Mr(&'a Snapshot, bool),
    Review(Option<&'a ReviewDraft>, bool),
    Finding(usize, &'a Finding),
    Post(&'a ReviewDraft),
    /// Its rule, and whether it keeps no item.
    Activity(Section<'a>, bool),
    /// An item, and whether it is the last.
    Item(Item<'a>, bool),
}

/// The MR's blocks, and what lays their rows out.
pub(crate) struct Forge<'a> {
    pub blocks: Vec<Block<'a>>,
    seen: Seen<'a>,
}

pub(crate) type Grid<'a> = shared::Grid<Forge<'a>>;

/// What the rows need beyond the MR.
pub(crate) struct Seen<'s> {
    pub noting: Option<&'s Noting>,
    pub said: &'s Said,
    pub cols: usize,
}

/// The MR's revision, the width, the folds and the filter, the draft and the box being typed.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    read: u64,
    cols: usize,
    cards: BTreeSet<String>,
    shown: Shown,
    draft: Option<ReviewDraft>,
    noting: Option<(String, Option<String>, Option<Drafted>, usize)>,
}

/// The selected worktree's MR at `cols` characters.
pub(crate) fn of<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Grid<'a> {
    let seen = Seen {
        noting: ui.session.noting.as_ref(),
        said: &ui.session.forge.said,
        cols: cols.max(INSET + MARK + 1),
    };
    let read = super::read(app);
    let draft = super::draft_of(app);
    let key = Key {
        read: read.map_or(0, |one| one.revision.get()),
        cols: seen.cols,
        cards: ui.session.cards.clone(),
        shown: ui.session.activity,
        draft: draft.cloned(),
        noting: seen.noting.map(|one| {
            let lines = one.buffer.lines();
            (one.thread.clone(), one.editing.clone(), one.drafted, lines)
        }),
    };
    let forge = Forge {
        blocks: read.map_or_else(Vec::new, |read| blocks(app, ui, read)),
        seen,
    };
    let starts = ui.session.forge.counted.of(key, || shared::count(&forge));
    shared::Grid::new(forge, starts)
}

/// The MR's section, the review's where it stands, then the activity's.
fn blocks<'a>(app: &'a AppState, ui: &Ui, read: &'a Snapshot) -> Vec<Block<'a>> {
    let shown = |key| super::cards::shown(ui, key);
    let mut out = vec![Block::Mr(read, shown(super::MR))];
    if super::stands(app, read) {
        let draft = super::draft_of(app);
        let open = shown(super::REVIEW);
        out.push(Block::Review(draft, open));
        if let Some(draft) = draft.filter(|_| open) {
            let findings = draft.findings.iter().enumerate();
            out.extend(findings.map(|(at, one)| Block::Finding(at, one)));
            out.push(Block::Post(draft));
        }
    }
    activity::blocks(&mut out, read, ui);
    out
}

impl<'a> Blocks for Forge<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let mut out = Out {
            rows: Vec::new(),
            seen: &self.seen,
        };
        match self.blocks[at] {
            Block::Mr(read, open) => out.mr(read, open),
            Block::Review(draft, open) => review::head(&mut out, (draft, open)),
            Block::Finding(at, one) => review::finding(&mut out, (at, one)),
            Block::Post(draft) => {
                out.push(Line::Acts, Owner::Review(Some(draft)), false);
                out.push(Line::Blank, Owner::Nothing, false);
            }
            Block::Activity(rule, empty) => activity::rule(&mut out, rule, empty),
            Block::Item(item, last) => activity::item(&mut out, &item, last),
        }
        out.rows
    }
}

/// The rows a block lays out, and what they need.
pub(super) struct Out<'a, 's> {
    rows: Vec<Row<'a>>,
    seen: &'s Seen<'a>,
}

impl<'a> Out<'a, '_> {
    fn mr(&mut self, read: &'a Snapshot, open: bool) {
        let owner = Owner::Section;
        self.push(Line::Section(Section::Mr(read, open)), owner, false);
        if open {
            let details = &read.details;
            for piece in wrap(&details.title, self.seen.cols - INSET) {
                self.push(Line::Title(piece), owner, false);
            }
            let by = format!(
                "by {} · {} into {}",
                details.author, details.source_branch, details.target_branch
            );
            self.push(Line::Words(by, Role::Faint), owner, false);
            if !details.description.trim().is_empty() {
                self.push(Line::Blank, owner, false);
                self.prose(&details.description, (Role::Muted, INSET), owner);
            }
        }
        self.push(Line::Blank, Owner::Nothing, false);
    }

    pub(super) fn push(&mut self, line: Line<'a>, owner: Owner<'a>, bar: bool) {
        self.rows.push(Row { line, owner, bar });
    }

    pub(super) fn noting(&self) -> Option<&'a Noting> {
        self.seen.noting
    }

    /// `text` as Markdown rows `inset` cells in.
    pub(super) fn prose(&mut self, text: &str, (role, inset): (Role, usize), owner: Owner<'a>) {
        let cols = self.seen.cols.saturating_sub(inset).max(1);
        let rows = self.seen.said.of(text, cols);
        for at in 0..rows.len() {
            let line = Line::Prose(rows.clone(), at, role, inset);
            self.push(line, owner, inset > INSET);
        }
    }

    /// The box being typed, a row a line, `inset` cells in.
    pub(super) fn typing(&mut self, noting: &'a Noting, inset: usize, owner: Owner<'a>) {
        for at in 0..noting.buffer.lines().max(1) {
            self.push(Line::Typing(noting, at, inset), owner, inset > INSET);
        }
    }
}

impl Row<'_> {
    /// What `y` copies of the row.
    pub(crate) fn text(&self) -> String {
        match &self.line {
            Line::Title(text) | Line::Words(text, _) | Line::Sub(text) => text.clone(),
            Line::Prose(rows, row, ..) => rows[*row]
                .spans
                .iter()
                .map(|one| one.text.as_str())
                .collect(),
            Line::Head(head, _) => [
                head.who.as_str(),
                &head.verb,
                head.target.as_deref().unwrap_or_default(),
            ]
            .join(" ")
            .trim_end()
            .to_string(),
            Line::Commit(sha, subject) => format!("{sha}  {subject}"),
            Line::Reply(note) => note.author.clone(),
            Line::Finding(one) => format!("{}:{}", one.path, one.line),
            _ => String::new(),
        }
    }
}
