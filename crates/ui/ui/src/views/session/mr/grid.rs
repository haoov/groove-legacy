//! The MR on a grid: every row one line high, every character one cell wide.

use std::borrow::Cow;

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_types::{Finding, ReviewDraft};
use groove_ui_kit::base::style::Role;

use super::MrAct;
use super::activity::Item;
use super::{ACTIVITY, MR, REVIEW};
use crate::Ui;
use crate::grid::{self as shared, Blocks, Field, Folding, Ground, Row, Said, Span, key_of, prose};
use crate::hit::Target;
use crate::views::session::Noting;
use crate::views::session::agent_pane::grid::wrap;
use crate::views::session::cards;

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
    /// An item, whether it is the last, and its key.
    Item(Item<'a>, bool, u64),
    /// No MR read: still on its way, or none on the branch.
    Absent(bool),
}

/// The MR's blocks, and what lays their rows out.
pub(crate) struct Forge<'a> {
    pub blocks: Vec<Block<'a>>,
    seen: Seen<'a>,
    revision: u64,
}

pub(crate) type Grid<'a> = shared::Grid<Forge<'a>>;

/// What the rows need beyond the MR.
pub(crate) struct Seen<'s> {
    pub noting: Option<&'s Noting>,
    pub said: &'s Said,
    pub cols: usize,
    /// The sections folded.
    pub shut: &'s std::collections::BTreeSet<String>,
}

/// The selected worktree's MR at `cols` characters, or why none shows.
pub(crate) fn of<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<'a>> {
    let read = super::read(app);
    let seen = Seen {
        noting: ui.session.noting.as_ref(),
        said: &ui.session.forge.said,
        cols: cols.max(WORDS + 1),
        shut: &ui.session.cards,
    };
    let blocks = match read {
        Some(read) => blocks(app, ui, read),
        None => vec![Block::Absent(super::held(app).is_some())],
    };
    let forge = Forge {
        blocks,
        seen,
        revision: key_of((
            read.map(|one| one.revision.get()),
            (app.delivery.held_stamp(), app.session.selected_stamp()),
            (ui.session.cards.stamp(), ui.session.activity),
            app.session.selected().map(|one| one.drafts.stamp()),
            ui.session.noting.stamp(),
        )),
    };
    Some(shared::Grid::kept(forge, &ui.session.forge.counted, cols))
}

/// The MR's section, the review's where it stands, then the activity's.
fn blocks<'a>(app: &'a AppState, ui: &Ui, read: &'a Snapshot) -> Vec<Block<'a>> {
    let shown = |key| cards::shown(ui, key);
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
        Block::Absent(_) => MR,
    }
}

impl<'a> Blocks for Forge<'a> {
    type Target = crate::hit::Target;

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
            Block::Item(_, _, key) => key,
            Block::Absent(held) => key_of(("absent", held)),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        let items = self.itemed(at).into_iter();
        items.flat_map(|(_, rows)| rows).collect()
    }

    fn itemed(&self, at: usize) -> shared::Itemed<'_> {
        let block = self.blocks[at];
        if let Block::Absent(held) = block {
            return shared::whole(vec![absent(held)]);
        }
        let mut out = Out::new(&self.seen);
        let key = section(block);
        out.fold = Some(Folding {
            target: Target::CardFold(key.to_string()),
            head: false,
            open: !self.seen.shut.contains(key),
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
            Block::Item(item, last, _) => activity::item(&mut out, &item, last),
            Block::Absent(_) => {}
        }
        out.itemed()
    }
}

/// The MR on its way, or none on the branch and the act that asks the agent to open it.
fn absent<'a>(held: bool) -> Row<'a> {
    let field = match held {
        true => Field::state("Reading the MR…", Role::Faint),
        false => Field::State {
            shown: "No MR on this branch yet.".into(),
            role: Role::Faint,
            act: Some(("ASK THE AGENT TO OPEN IT", Target::MrAct(MrAct::Create))),
        },
    };
    field.row()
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

    /// The box being typed, wrapped, from cell `inset` on the sunk ground.
    pub(super) fn typing(&mut self, noting: &'a Noting, inset: usize, owner: Owner<'a>) {
        use crate::views::session::diff::wrap::{marked, pieces};
        let buffer = noting.input.buffer();
        let room = self.seen.cols.saturating_sub(inset + 1);
        for piece in pieces(noting.input.text(), room) {
            let (text, caret, held) = marked(buffer, piece);
            let mut row = lead(inset > INSET);
            row.to(inset).push(Span::thin(text, Role::Text));
            row.caret = caret.map(|column| inset + column);
            row.block = noting.input.normal();
            row.selected =
                held.map(|(from, to, past)| (inset + from, inset + to + usize::from(past)));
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
