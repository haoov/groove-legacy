//! The bare keys of NORMAL, by the regions that hear them.

use crate::input::Key;
use crate::keymode::Region::{
    self, Chat, Code, Forge, Object, Overview, Rail, Reading, Sidebar, Table, Terminal,
};
use crate::views::session::agent_pane::proposed::ProposedAct;

/// What a NORMAL key does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Normal {
    Down,
    Up,
    Left,
    Right,
    LineStart,
    LineEnd,
    Top,
    Bottom,
    HalfDown,
    HalfUp,
    Insert,
    Keys,
    /// The command line on the agent's line.
    Line,
    TurnBack,
    TurnOn,
    Fold,
    Open,
    Copy,
    /// The menu a right click on the held row opens.
    Menu,
    /// The held row opened in the other pane.
    Split,
    Proposal(ProposedAct),
    /// A key the row held on FORGE or the Overview answers.
    Act(char),
    /// The region's own handler takes the key as it is.
    Own,
    /// Listed in the keys popup, run elsewhere.
    Listed,
}

/// One NORMAL key.
pub struct Bare {
    pub key: Key,
    pub ctrl: bool,
    pub shown: &'static str,
    pub label: &'static str,
    pub group: &'static str,
    pub regions: &'static [Region],
    pub act: Normal,
}

const ALL: &[Region] = &[
    Rail, Sidebar, Code, Table, Chat, Forge, Overview, Object, Reading, Terminal,
];
const LISTS: &[Region] = &[Rail, Sidebar];
const PAGES: &[Region] = &[
    Rail, Sidebar, Code, Table, Chat, Forge, Overview, Object, Reading, Terminal,
];
const ROWS: &[Region] = &[Rail, Chat, Forge, Overview, Object];

mod made;

use Key::Char as C;
use Normal as N;
use made::{act, bare, held, planned};

pub const BARE: [Bare; 56] = [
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
    bare((C('?'), false, "?"), ("these keys", "Mode"), ALL, N::Keys),
    bare((C('j'), false, "j"), ("down", "Move"), ALL, N::Down),
    bare((C('k'), false, "k"), ("up", "Move"), ALL, N::Up),
    bare((C('h'), false, "h"), ("left", "Move"), &[Code], N::Left),
    bare((C('l'), false, "l"), ("right", "Move"), &[Code], N::Right),
    bare((C('h'), false, "h"), ("fold", "Move"), &[Sidebar], N::Left),
    bare(
        (C('h'), false, "h"),
        ("the held row's tab on the left", "Move"),
        &[Forge, Object],
        N::Left,
    ),
    bare(
        (C('l'), false, "l"),
        ("the held row's tab on the right", "Move"),
        &[Forge, Object],
        N::Right,
    ),
    bare(
        (C('l'), false, "l"),
        ("unfold", "Move"),
        &[Sidebar],
        N::Right,
    ),
    bare(
        (C('0'), false, "0"),
        ("line start", "Move"),
        &[Code],
        N::LineStart,
    ),
    bare(
        (C('$'), false, "$"),
        ("line end", "Move"),
        &[Code],
        N::LineEnd,
    ),
    bare((C('g'), false, "g"), ("top", "Move"), PAGES, N::Top),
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
        (Key::Enter, false, "enter"),
        ("open", "Open"),
        LISTS,
        N::Own,
    ),
    bare(
        (C(' '), false, "space"),
        ("open, the keys kept here", "Open"),
        &[Sidebar],
        N::Own,
    ),
    bare(
        (Key::Escape, false, "esc"),
        ("the agent's line", "Mode"),
        &[Terminal],
        N::Line,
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
        (C(':'), false, ":"),
        ("the row's menu, as a right click", "Open"),
        &[Rail, Sidebar, Table, Chat, Forge, Overview, Object],
        N::Menu,
    ),
    bare(
        (C('O'), false, "O"),
        ("open it in split: a file, a job, logs", "Open"),
        &[Sidebar, Forge, Object],
        N::Split,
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
    bare(
        (C(' '), false, "space"),
        ("fold or unfold", "Open"),
        ROWS,
        N::Fold,
    ),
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
        &[
            Rail, Sidebar, Chat, Forge, Overview, Table, Object, Terminal,
        ],
        N::Copy,
    ),
    bare(
        (C('r'), false, "r"),
        ("run the proposed command", "Open"),
        &[Chat],
        N::Proposal(ProposedAct::Run),
    ),
    bare(
        (C('e'), false, "e"),
        ("edit the proposed command", "Open"),
        &[Chat],
        N::Proposal(ProposedAct::Edit),
    ),
    bare(
        (C('d'), false, "d"),
        ("drop the proposed command", "Open"),
        &[Chat],
        N::Proposal(ProposedAct::Drop),
    ),
    act(('r', "r"), "reply to the thread"),
    act(('x', "x"), "resolve or reopen the thread"),
    act(('o', "o"), "show its line on DIFF"),
    act(('e', "e"), "edit your note or the draft"),
    act(('d', "d"), "delete your note, drop a finding"),
    act(('p', "p"), "post the review"),
    act(('a', "a"), "ask the agent to review"),
    bare(
        (C(' '), false, "space"),
        ("fold the scope or open the gap", "Open"),
        &[Code],
        N::Fold,
    ),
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

/// What the key does in NORMAL in `region`, if it is one of its keys.
pub fn normal(region: Region, key: Key, ctrl: bool) -> Option<Normal> {
    let heard = |one: &&Bare| one.key == key && one.ctrl == ctrl && one.regions.contains(&region);
    let found = BARE.iter().filter(|one| one.act != N::Listed).find(heard);
    found.map(|one| one.act)
}
