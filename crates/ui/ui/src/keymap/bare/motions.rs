//! The keys that move NORMAL's block cursor and select what they cross.

use groove_ui_kit::grid::motion::{Seek, Word};

use super::Normal as N;
use super::made::bare;
use super::{Bare, MOVES, PAGES, Part, Spot};
use crate::input::Key;
use crate::keymap::Action as A;
use crate::keymode::Region::{self, Chat, Code, Forge, Object, Overview, Reading, Table};
use Key::Char as C;

const VIEWS: &[Region] = &[Code, Table, Chat, Forge, Overview, Object, Reading];

const fn moved(key: char, shown: &'static str, label: &'static str, act: N) -> Bare {
    bare((C(key), false, shown), (label, "Move"), MOVES, act)
}

const fn chose(key: char, shown: &'static str, label: &'static str, act: N) -> Bare {
    bare((C(key), false, shown), (label, "Select"), MOVES, act)
}

const fn sought(key: char, label: &'static str, (back, before): (bool, bool)) -> Bare {
    let shown = match key {
        'f' => "f",
        't' => "t",
        'F' => "F",
        _ => "T",
    };
    chose(key, shown, label, N::Seeking(Seek { back, before }))
}

/// `prefix` then `key`.
const fn after(prefix: &'static str, (key, shown): (char, &'static str), bare: Bare) -> Bare {
    Bare {
        prefix,
        key: C(key),
        shown,
        ..bare
    }
}

pub const MOTIONS: [Bare; 26] = [
    bare(
        (C('a'), false, "a"),
        ("type after the cursor", "Mode"),
        &[Code],
        N::Append(Spot::After),
    ),
    bare(
        (C('A'), false, "A"),
        ("type at the line's end", "Mode"),
        &[Code],
        N::Append(Spot::LineEnd),
    ),
    bare(
        (C('I'), false, "I"),
        ("type at the line's first letter", "Mode"),
        &[Code],
        N::Append(Spot::FirstLetter),
    ),
    bare(
        (Key::Tab, false, "tab"),
        ("the row's next tab, the table's next column", "Move"),
        MOVES,
        N::Field(true),
    ),
    bare(
        (Key::Tab, false, "shift+tab"),
        ("the row's tab before, the table's column before", "Move"),
        MOVES,
        N::Field(false),
    ),
    bare(
        (C('^'), false, "^"),
        ("first letter", "Move"),
        MOVES,
        N::FirstLetter,
    ),
    chose('w', "w", "select to the next word", N::Word(Word::Next)),
    chose('e', "e", "select to the word's end", N::Word(Word::End)),
    chose(
        'b',
        "b",
        "select back to the word's start",
        N::Word(Word::Back),
    ),
    sought('f', "select to a letter", (false, false)),
    sought('t', "select to before a letter", (false, true)),
    sought('F', "select back to a letter", (true, false)),
    sought('T', "select back to after a letter", (true, true)),
    chose(';', ";", "the selection back to the cursor", N::Collapse),
    bare(
        (C('v'), false, "v"),
        ("VISUAL: extend by cells", "Mode"),
        MOVES,
        N::Visual(false),
    ),
    bare(
        (C('V'), false, "V"),
        ("VISUAL: extend by rows", "Mode"),
        MOVES,
        N::Visual(true),
    ),
    moved('H', "H", "the top row in sight", N::Sight(Part::Top)),
    moved('M', "M", "the middle row in sight", N::Sight(Part::Middle)),
    moved('L', "L", "the last row in sight", N::Sight(Part::Foot)),
    after(
        "g",
        ('g', "gg"),
        bare((C('g'), false, ""), ("top", "Move"), PAGES, N::Top),
    ),
    after(
        "g",
        ('t', "gt"),
        bare(
            (C('t'), false, ""),
            ("next view", "Move"),
            VIEWS,
            N::Run(A::NextTab),
        ),
    ),
    after(
        "g",
        ('T', "gT"),
        bare(
            (C('T'), false, ""),
            ("view before", "Move"),
            VIEWS,
            N::Run(A::PreviousTab),
        ),
    ),
    bare(
        (C('q'), false, "q"),
        (
            "back: the MR from a job's log, the working tree from a commit",
            "Move",
        ),
        VIEWS,
        N::Run(A::Back),
    ),
    after(
        "z",
        ('t', "zt"),
        bare(
            (C('t'), false, ""),
            ("the row to the top", "Scroll"),
            MOVES,
            N::Scroll(Part::Top),
        ),
    ),
    after(
        "z",
        ('z', "zz"),
        bare(
            (C('z'), false, ""),
            ("the row to the middle", "Scroll"),
            MOVES,
            N::Scroll(Part::Middle),
        ),
    ),
    after(
        "z",
        ('b', "zb"),
        bare(
            (C('b'), false, ""),
            ("the row to the foot", "Scroll"),
            MOVES,
            N::Scroll(Part::Foot),
        ),
    ),
];
