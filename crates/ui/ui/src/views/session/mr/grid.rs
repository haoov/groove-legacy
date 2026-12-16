//! The MR on a grid: every row one line high, every character one cell wide.

use std::borrow::Cow;
use std::collections::BTreeSet;

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_types::{Finding, ReviewDraft, Timestamp};
use groove_ui_kit::base::style::Role;

use super::activity::Item;
use super::{ACTIVITY, MR, REVIEW, Shown};
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{self as shared, Blocks, Fold, Ground, Row, Said, Span, key_of, prose};
use crate::views::session::agent_pane::grid::wrap;
use crate::views::session::{Drafted, Noting};

mod activity;
mod acts;
mod head;
mod review;
pub(crate) mod section;

pub(crate) use acts::{acts, owned};

/// The cells a section's rows stand in from its rule.
pub(crate) const INSET: usize = 2;
/// The cells the activity's mark and its space take.
pub(crate) const MARK: usize = 2;
/// Where an item's words start: past the inset and the mark.
const WORDS: usize = INSET + MARK;

/// What a row's keys act on.
#[derive(Clone, Copy)]
pub(crate) enum Owner<'a> {
    Nothing,
    Section,
    /// A thread, and which of its notes.
    Thread(&'a groove_types::MrThread, usize),
    Commit(&'a str),
    Says,
    Finding(usize, &'a Finding),
    Review(Option<&'a ReviewDraft>),
}

/// What lays out its own rows: a section, a finding, the draft's keys, an activity item.
#[derive(Clone, Copy)]
pub(crate) enum Block<'a> {
    Mr(&'a Snapshot, bool),
    Review(Option<&'a ReviewDraft>, bool),
    Finding(usize, &'a Finding),
    Post(&'a ReviewDraft),
    /// Its rule, and whether it keeps no item.
    Activity(section::Section<'a>, bool),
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
    pub now: Timestamp,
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

/// The selected worktree's MR at `cols` characters, once its forge has read it.
pub(crate) fn of<'a>(
    app: &'a AppState,
    ui: &'a Ui,
    (cols, now): (usize, Timestamp),
) -> Option<Grid<'a>> {
    let read = super::read(app)?;
    let seen = Seen {
        noting: ui.session.noting.as_ref(),
        said: &ui.session.forge.said,
        cols: cols.max(WORDS + 1),
        now,
    };
    let key = Key {
        read: read.revision.get(),
        cols: seen.cols,
        cards: ui.session.cards.clone(),
        shown: ui.session.activity,
        draft: super::draft_of(app).cloned(),
        noting: seen.noting.map(|one| {
            let lines = one.buffer.lines();
            (one.thread.clone(), one.editing.clone(), one.drafted, lines)
        }),
    };
    let forge = Forge {
        blocks: blocks(app, ui, read),
        seen,
    };
    let starts = ui.session.forge.counted.of(key, || shared::count(&forge));
    Some(shared::Grid::new(forge, starts))
}

/// The MR's section, the review's where it stands, then the activity's.
fn blocks<'a>(app: &'a AppState, ui: &Ui, read: &'a Snapshot) -> Vec<Block<'a>> {
    let shown = |key| super::cards::shown(ui, key);
    let mut out = vec![Block::Mr(read, shown(MR))];
    if super::stands(app, read) {
        let draft = super::draft_of(app);
        let open = shown(REVIEW);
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

/// The section a block stands in, by the key its fold is kept under.
fn section(block: Block) -> &'static str {
    match block {
        Block::Mr(..) => MR,
        Block::Review(..) | Block::Finding(..) | Block::Post(_) => REVIEW,
        Block::Activity(..) | Block::Item(..) => ACTIVITY,
    }
}

impl<'a> Blocks for Forge<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn key(&self, at: usize) -> u64 {
        match self.blocks[at] {
            Block::Mr(..) | Block::Review(..) | Block::Activity(..) => {
                key_of(section(self.blocks[at]))
            }
            Block::Finding(at, _) => key_of((REVIEW, at)),
            Block::Post(_) => key_of((REVIEW, "post")),
            Block::Item(Item::Thread(one), _) => key_of(("thread", &one.id)),
            Block::Item(Item::Event(one), _) => key_of((one.at, &one.who)),
        }
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let block = self.blocks[at];
        let mut out = Out::new(&self.seen, (self.key(at), 0));
        let key = section(block);
        out.fold = Some(Fold {
            target: Target::CardFold(key.to_string()),
            head: (key_of(key), 0),
        });
        match block {
            Block::Mr(read, open) => out.mr(read, open),
            Block::Review(draft, open) => review::head(&mut out, (draft, open)),
            Block::Finding(at, one) => review::finding(&mut out, (at, one)),
            Block::Post(draft) => {
                out.keys(Owner::Review(Some(draft)), false);
                out.blank(false);
            }
            Block::Activity(rule, empty) => activity::rule(&mut out, rule, empty),
            Block::Item(item, last) => activity::item(&mut out, &item, last),
        }
        out.rows
    }
}

pub(super) type Out<'a, 's> = shared::Out<'a, 's, Seen<'a>>;

/// A row with the gutter's `│` on it where `bar`.
pub(super) fn lead<'a>(bar: bool) -> Row<'a> {
    let mut row = Row::blank();
    if bar {
        row.to(INSET).push(Span::sign("│", Role::Ghost));
    }
    row
}

impl<'a> Out<'a, '_> {
    fn mr(&mut self, read: &'a Snapshot, open: bool) {
        let rule = section::ruled(self, section::Section::Mr(read, open));
        self.push(rule);
        if open {
            let details = &read.details;
            for piece in wrap(&details.title, self.seen.cols - INSET) {
                let mut row = Row::blank();
                row.to(INSET).push(Span::named(piece, Role::Text));
                self.put(row, Owner::Section);
            }
            let by = format!(
                "by {} · {} into {}",
                details.author, details.source_branch, details.target_branch
            );
            self.words(by, (Role::Faint, INSET), Owner::Section);
            if !details.description.trim().is_empty() {
                self.blank(false);
                self.prose(&details.description, (Role::Muted, INSET), Owner::Section);
            }
        }
        self.blank(false);
    }

    /// `row`, answering the keys of `owner`.
    pub(super) fn put(&mut self, mut row: Row<'a>, owner: Owner<'a>) {
        row.acts = acts::keyed(owner);
        row.enter = row.enter.or_else(|| acts::entered(owner));
        self.push(row);
    }

    pub(super) fn blank(&mut self, bar: bool) {
        self.push(lead(bar));
    }

    /// `text` in `role` from cell `at`, past the gutter when it stands in it.
    pub(super) fn words(
        &mut self,
        text: impl Into<Cow<'a, str>>,
        (role, at): (Role, usize),
        owner: Owner<'a>,
    ) {
        let mut row = lead(at > INSET);
        row.to(at).push(Span::thin(text, role));
        self.put(row, owner);
    }

    /// `text` as Markdown rows from cell `inset`.
    pub(super) fn prose(&mut self, text: &str, (role, inset): (Role, usize), owner: Owner<'a>) {
        let seen = (self.seen.said, self.seen.cols);
        for row in prose::rows(seen, text, (role, inset), &lead(inset > INSET)) {
            self.put(row, owner);
        }
    }

    /// The box being typed, a row a line, from cell `inset` on the sunk ground.
    pub(super) fn typing(&mut self, noting: &'a Noting, inset: usize, owner: Owner<'a>) {
        let caret = noting.buffer.caret();
        for at in 0..noting.buffer.lines().max(1) {
            let text = noting.buffer.line(at).unwrap_or_default();
            let mut row = lead(inset > INSET);
            let text = text.trim_end_matches('\n').to_string();
            row.to(inset).push(Span::thin(text, Role::Text));
            row.caret = (caret.line == at).then_some(inset + caret.column);
            (row.ground, row.inset) = (Ground::Well, inset);
            self.put(row, owner);
        }
    }

    /// The keys `owner` answers, each a click.
    pub(super) fn keys(&mut self, owner: Owner<'a>, bar: bool) {
        let mut row = lead(bar);
        row.to(if bar { WORDS } else { INSET });
        row.spans.extend(acts::shown(acts(owner)));
        self.put(row, owner);
    }
}
