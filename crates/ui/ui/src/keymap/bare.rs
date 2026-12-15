//! The bare keys of NORMAL, by the regions that hear them.

use crate::input::Key;
use crate::keymode::Region::{self, Code, Rail, Reading, Sidebar, Table, Terminal};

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

const ALL: &[Region] = &[Rail, Sidebar, Code, Table, Reading, Terminal];
const LISTS: &[Region] = &[Rail, Sidebar, Table];
const PAGES: &[Region] = &[Rail, Sidebar, Code, Table, Reading];

const fn bare(
    (key, ctrl, shown): (Key, bool, &'static str),
    (label, group): (&'static str, &'static str),
    regions: &'static [Region],
    act: Normal,
) -> Bare {
    Bare {
        key,
        ctrl,
        shown,
        label,
        group,
        regions,
        act,
    }
}

use Key::Char as C;
use Normal as N;

pub const BARE: [Bare; 22] = [
    bare(
        (C('i'), false, "i"),
        ("type here", "Mode"),
        &[Code, Terminal],
        N::Insert,
    ),
    bare(
        (C('i'), false, "i"),
        ("type to the agent", "Mode"),
        &[Reading],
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
    bare((C('y'), false, "y"), ("its YAML", "Open"), &[Table], N::Own),
    bare(
        (C('l'), false, "l"),
        ("its logs, on pods", "Open"),
        &[Table],
        N::Own,
    ),
    bare(
        (C('['), false, "[ ]"),
        ("the other list", "Open"),
        &[Sidebar],
        N::Own,
    ),
    bare(
        (Key::Enter, false, "enter · esc"),
        ("allow or refuse the ask", "Open"),
        &[Reading],
        N::Listed,
    ),
];

/// What the key does in NORMAL in `region`, if it is one of its keys.
pub fn normal(region: Region, key: Key, ctrl: bool) -> Option<Normal> {
    let heard = |one: &&Bare| one.key == key && one.ctrl == ctrl && one.regions.contains(&region);
    let found = BARE.iter().filter(|one| one.act != N::Listed).find(heard);
    found.map(|one| one.act)
}
