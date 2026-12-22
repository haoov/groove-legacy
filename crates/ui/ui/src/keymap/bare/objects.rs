//! `mi` and `ma`: the object under the cursor, or the next one, selected.

use super::Normal as N;
use super::{Bare, Piece};
use crate::input::Key::Char as C;
use crate::keymode::Region::{self, Chat, Code, Forge, Object, Overview, Table, Terminal};

const ROWS: &[Region] = &[Table, Chat, Forge, Overview, Object, Terminal];
const CODE: &[Region] = &[Code];

const fn object(
    (inner, key, shown): (bool, char, &'static str),
    label: &'static str,
    regions: &'static [Region],
    what: Piece,
) -> Bare {
    Bare {
        prefix: if inner { "mi" } else { "ma" },
        key: C(key),
        ctrl: false,
        shown,
        label,
        group: "Select",
        regions,
        act: N::Object(inner, what),
    }
}

pub const OBJECTS: [Bare; 18] = [
    object((true, 'v', "miv"), "a value, a cell", ROWS, Piece::Value),
    object(
        (false, 'v', "mav"),
        "a value and its blanks",
        ROWS,
        Piece::Value,
    ),
    object(
        (true, 'i', "mii"),
        "the item, its head left out",
        ROWS,
        Piece::Item,
    ),
    object((false, 'i', "mai"), "the whole item", ROWS, Piece::Item),
    object((true, '(', "mi("), "inside ( )", CODE, Piece::Pair('(')),
    object(
        (false, '(', "ma("),
        "( ) and inside",
        CODE,
        Piece::Pair('('),
    ),
    object((true, '[', "mi["), "inside [ ]", CODE, Piece::Pair('[')),
    object(
        (false, '[', "ma["),
        "[ ] and inside",
        CODE,
        Piece::Pair('['),
    ),
    object((true, '{', "mi{"), "inside { }", CODE, Piece::Pair('{')),
    object(
        (false, '{', "ma{"),
        "{ } and inside",
        CODE,
        Piece::Pair('{'),
    ),
    object((true, '"', "mi\""), "inside \" \"", CODE, Piece::Pair('"')),
    object(
        (false, '"', "ma\""),
        "\" \" and inside",
        CODE,
        Piece::Pair('"'),
    ),
    object((true, '\'', "mi'"), "inside ' '", CODE, Piece::Pair('\'')),
    object(
        (false, '\'', "ma'"),
        "' ' and inside",
        CODE,
        Piece::Pair('\''),
    ),
    object((true, '`', "mi`"), "inside ` `", CODE, Piece::Pair('`')),
    object(
        (false, '`', "ma`"),
        "` ` and inside",
        CODE,
        Piece::Pair('`'),
    ),
    object((true, 'b', "mib"), "inside the block", CODE, Piece::Block),
    object((false, 'b', "mab"), "the whole block", CODE, Piece::Block),
];
