//! The bare keys of NORMAL, by the regions that hear them.

use crate::input::Key;
use crate::keymode::Region::{
    self, Chat, Code, Forge, Object, Overview, Rail, Reading, Sidebar, Table, Terminal,
};
pub use normal::{Normal, Part, Piece, Spot, edits, passes, shifted};

/// One NORMAL key, after the keys of its prefix.
pub struct Bare {
    pub prefix: &'static str,
    pub key: Key,
    pub ctrl: bool,
    pub shown: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub regions: &'static [Region],
    pub act: Normal,
}

pub(super) const ALL: &[Region] = &[
    Rail, Sidebar, Code, Table, Chat, Forge, Overview, Object, Reading, Terminal,
];
const LISTS: &[Region] = &[Rail, Sidebar];
pub(super) const PAGES: &[Region] = &[
    Rail, Sidebar, Code, Table, Chat, Forge, Overview, Object, Reading, Terminal,
];
const ROWS: &[Region] = &[Chat, Forge, Overview, Object];
pub(super) const MOVES: &[Region] = &[Code, Table, Chat, Forge, Overview, Object, Terminal];
const FOLDS: &[Region] = &[Code, Chat, Forge, Overview, Object];

mod leader;
mod lists;
mod made;
mod motions;
mod normal;
mod objects;
mod verbs;

pub use leader::{GROUPS, LEADER};

use Key::Char as C;
use Normal as N;
use made::{act, bare, held, planned, zed};

pub const BARE: [Bare; 55] = [
    bare(
        (C('i'), false, "i"),
        ("type here", "Mode"),
        &[Code, Terminal],
        N::Insert,
    ),
    bare(
        (C('i'), false, "i"),
        ("type to the agent", "Mode"),
        &[Chat, Forge, Reading],
        N::Insert,
    ),
    bare(
        (Key::Escape, false, "esc"),
        ("stop typing", "Mode"),
        &[Code],
        N::Listed,
    ),
    bare(
        (Key::Escape, false, "alt+esc"),
        ("stop typing", "Mode"),
        &[Terminal],
        N::Listed,
    ),
    bare(
        (C(':'), false, ":"),
        ("the command line", "Mode"),
        ALL,
        N::Command,
    ),
    bare((C('/'), false, "/"), ("search", "Search"), ALL, N::Search),
    bare((C('n'), false, "n"), ("next hit", "Search"), ALL, N::Next),
    bare(
        (C('N'), false, "N"),
        ("hit before", "Search"),
        ALL,
        N::Previous,
    ),
    bare((C('j'), false, "j"), ("down", "Move"), ALL, N::Down),
    bare((C('k'), false, "k"), ("up", "Move"), ALL, N::Up),
    bare(
        (C('h'), false, "h"),
        ("left, a column in a table", "Move"),
        MOVES,
        N::Left,
    ),
    bare(
        (C('l'), false, "l"),
        ("right, a column in a table", "Move"),
        MOVES,
        N::Right,
    ),
    bare(
        (C('0'), false, "0"),
        ("line start", "Move"),
        MOVES,
        N::LineStart,
    ),
    bare(
        (C('$'), false, "$"),
        ("line end", "Move"),
        MOVES,
        N::LineEnd,
    ),
    bare((C('G'), false, "G"), ("bottom", "Move"), PAGES, N::Bottom),
    bare(
        (C('d'), true, "ctrl+d"),
        ("half a page down", "Move"),
        ALL,
        N::HalfDown,
    ),
    bare(
        (C('u'), true, "ctrl+u"),
        ("half a page up", "Move"),
        ALL,
        N::HalfUp,
    ),
    bare(
        (Key::Escape, false, "esc"),
        ("the agent's line", "Mode"),
        &[Terminal],
        N::Line(false),
    ),
    bare(
        (Key::Enter, false, "enter"),
        ("open the object on Describe", "Open"),
        &[Table],
        N::Open,
    ),
    bare(
        (Key::Enter, false, "enter"),
        ("open the link, or fold", "Open"),
        &[Object],
        N::Open,
    ),
    bare(
        (C(','), false, ","),
        ("the row's menu: a right click's, then its actions", "Open"),
        &[Rail, Sidebar, Table, Chat, Forge, Overview, Object],
        N::Menu,
    ),
    bare(
        (C('s'), false, "s"),
        ("open it below", "Open"),
        &[Sidebar],
        N::Below,
    ),
    bare(
        (C('v'), false, "v"),
        ("open it beside", "Open"),
        &[Sidebar],
        N::Beside,
    ),
    held(('l', "l"), &[Table], "its logs, on pods"),
    held(
        ('s', "s"),
        &[Table, Object],
        "sync it, on Applications and their resources",
    ),
    held(
        ('r', "r"),
        &[Object],
        "refresh it, on an Application's band",
    ),
    held(('p', "p"), &[Table], "pin the list, on its band"),
    bare(
        (Key::Enter, false, "enter · esc"),
        ("allow or refuse the ask", "Open"),
        &[Chat],
        N::Listed,
    ),
    bare(
        (C('{'), false, "{"),
        ("the turn before", "Move"),
        ROWS,
        N::TurnBack,
    ),
    bare(
        (C('}'), false, "}"),
        ("the turn after", "Move"),
        ROWS,
        N::TurnOn,
    ),
    zed(('a', "za"), "fold or unfold", FOLDS, N::Fold),
    zed(('o', "zo"), "unfold", FOLDS, N::FoldOpen),
    zed(('c', "zc"), "fold", FOLDS, N::FoldClose),
    bare(
        (Key::Enter, false, "enter"),
        ("open: the hunk, the steps, the answer", "Open"),
        &[Chat],
        N::Open,
    ),
    bare(
        (Key::Enter, false, "enter"),
        ("open: the line, the commit", "Open"),
        &[Forge],
        N::Open,
    ),
    bare(
        (C('y'), false, "y"),
        ("copy the row", "Open"),
        LISTS,
        N::Copy,
    ),
    bare(
        (C('y'), false, "y"),
        ("copy the selection", "Select"),
        MOVES,
        N::Copy,
    ),
    held(('r', "r"), &[Chat], "run the proposed command"),
    held(('e', "e"), &[Chat], "edit the proposed command"),
    held(('d', "d"), &[Chat], "drop the proposed command"),
    act(('r', "r"), "reply to the thread"),
    act(('x', "x"), "resolve or reopen the thread"),
    act(('o', "o"), "show its line on DIFF"),
    act(('e', "e"), "edit your note or the draft"),
    act(('d', "d"), "delete your note, drop a finding"),
    act(('p', "p"), "post the review"),
    act(('a', "a"), "ask the agent to review"),
    bare(
        (Key::Enter, false, "enter"),
        (
            "open: the page, the step, the worktree on FORGE or DIFF",
            "Open",
        ),
        &[Overview],
        N::Open,
    ),
    planned(('x', "x"), "tick the step or open it again"),
    planned(('e', "e"), "edit the step"),
    planned(('d', "d"), "remove the step"),
    planned(('J', "J"), "move the step down"),
    planned(('K', "K"), "move the step up"),
    planned(('a', "a"), "add a step"),
    planned(('o', "o"), "open the task at its source, or the worktree"),
];

/// Every NORMAL key: the bare ones, the lists', then the leader's.
pub fn every() -> impl Iterator<Item = &'static Bare> {
    let bare = BARE.iter().chain(motions::MOTIONS.iter());
    let bare = bare
        .chain(objects::OBJECTS.iter())
        .chain(verbs::VERBS.iter());
    bare.chain(lists::LISTED.iter()).chain(LEADER.iter())
}

/// What `key` does after `prefix` in `region`; a row's actions answer only in its menu.
pub fn normal(region: Region, (prefix, key): (&str, Key), ctrl: bool) -> Option<Normal> {
    let heard = |one: &&Bare| {
        (one.prefix, one.key, one.ctrl) == (prefix, key, ctrl) && one.regions.contains(&region)
    };
    let bare = |one: &&Bare| !matches!(one.act, N::Listed | N::Act(_));
    every().filter(bare).find(heard).map(|one| one.act)
}

/// Whether the keys `typed` start a longer run of keys in `region`.
pub fn prefixes(region: Region, typed: &str) -> bool {
    every().any(|one| one.prefix.starts_with(typed) && one.regions.contains(&region))
}

/// What the row action on `key` does in `region`, as its menu says it.
pub fn action(region: Region, key: char) -> Option<&'static str> {
    let heard = |one: &&Bare| one.act == N::Act(key) && one.regions.contains(&region);
    BARE.iter().find(heard).map(|one| one.label)
}
