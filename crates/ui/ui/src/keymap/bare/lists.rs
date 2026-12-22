//! The keys of the rail and the sidebar: lists walked by `j` and `k`, each letter one act.

use super::made::bare;
use super::{Bare, LISTS, Normal as N};
use crate::input::Key::{self, Char as C};
use crate::keymode::Region::{Rail, Sidebar};

pub const LISTED: [Bare; 9] = [
    bare(
        (C('h'), false, "h"),
        ("fold, or to the fold's head", "Move"),
        LISTS,
        N::Out,
    ),
    bare((C('l'), false, "l"), ("unfold", "Move"), LISTS, N::FoldOpen),
    bare(
        (Key::Enter, false, "enter"),
        ("open", "Open"),
        LISTS,
        N::Own,
    ),
    bare(
        (C('o'), false, "o"),
        ("show it, keep the keys", "Open"),
        LISTS,
        N::Show,
    ),
    bare((C('r'), false, "r"), ("rename", "Open"), LISTS, N::Rename),
    bare(
        (C('J'), false, "J"),
        ("move it down", "Open"),
        &[Rail],
        N::MoveDown,
    ),
    bare(
        (C('K'), false, "K"),
        ("move it up", "Open"),
        &[Rail],
        N::MoveUp,
    ),
    bare(
        (C('Y'), false, "Y"),
        ("copy its absolute path", "Open"),
        &[Sidebar],
        N::CopyPath,
    ),
    bare(
        (C('t'), false, "t"),
        ("a tree or a list", "Open"),
        &[Sidebar],
        N::Listing,
    ),
];
