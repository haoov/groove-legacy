//! The verbs on the code's and every line's selection.

use super::made::bare;
use super::{Bare, Normal as N};
use crate::input::Key;
use crate::keymode::Region::Code;
use Key::Char as C;

const fn verb(key: char, shown: &'static str, label: &'static str, act: N) -> Bare {
    bare((C(key), false, shown), (label, "Edit"), &[Code], act)
}

pub const VERBS: [Bare; 10] = [
    verb('d', "d", "delete the selection", N::Erase(false)),
    verb('c', "c", "delete the selection and type", N::Erase(true)),
    verb('x', "x", "cut the selection to the clipboard", N::Cut),
    verb('r', "r", "write a letter over the selection", N::Replacing),
    verb('p', "p", "put the clipboard after", N::Put(true)),
    verb('P', "P", "put the clipboard before", N::Put(false)),
    verb('u', "u", "undo", N::Undo(false)),
    verb('U', "U", "redo", N::Undo(true)),
    verb('o', "o", "open a line below", N::Opened(false)),
    verb('O', "O", "open a line above", N::Opened(true)),
];
