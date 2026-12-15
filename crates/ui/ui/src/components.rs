//! Pieces made of widgets that know what Groove holds: code, a delivery, an ask.

mod ask;
pub(crate) mod cells;
mod code;
pub(crate) mod delivery;

pub(crate) use ask::asks_to;
pub use code::{
    Acting, Block, Field, Gutters, Header, Line, Noted, Outline, Rows, Tile, across_extent,
    chars_of, code, code_at, height, label_role, visible,
};
pub use delivery::{mr_link, review_said};
