//! Where each block's rows start, kept across frames until the conversation or its folds change.

use std::cell::RefCell;
use std::rc::Rc;

use super::Seen;
use crate::views::session::agent_pane::rows::Row;

pub(crate) type Starts = Rc<Vec<usize>>;

/// The conversation's revision, the width, and what is open, typed and dropped.
#[derive(Debug, Clone, PartialEq)]
struct Key {
    revision: u64,
    cols: usize,
    opened: Vec<String>,
    typed: Vec<String>,
    dropped: Vec<String>,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Counted {
    kept: RefCell<Option<(Key, Starts)>>,
}

/// What the starts depend on beyond the conversation's revision.
pub(crate) struct Asked<'s> {
    pub revision: u64,
    pub cols: usize,
    pub opened: &'s [String],
    pub typed: &'s [String],
    pub dropped: &'s [String],
}

impl Counted {
    /// The starts kept for `asked`, or `count`'s, kept in their place.
    pub(crate) fn of(&self, asked: Asked, count: impl FnOnce() -> Vec<usize>) -> Starts {
        let mut kept = self.kept.borrow_mut();
        if let Some((key, starts)) = kept.as_ref()
            && key.revision == asked.revision
            && key.cols == asked.cols
            && key.opened == asked.opened
            && key.typed == asked.typed
            && key.dropped == asked.dropped
        {
            return starts.clone();
        }
        let starts: Starts = Rc::new(count());
        let key = Key {
            revision: asked.revision,
            cols: asked.cols,
            opened: asked.opened.to_vec(),
            typed: asked.typed.to_vec(),
            dropped: asked.dropped.to_vec(),
        };
        *kept = Some((key, starts.clone()));
        starts
    }
}

/// Where each block's rows start, its blank counted, then the row past the last.
pub(super) fn count(blocks: &[Row], seen: &Seen) -> Vec<usize> {
    let mut starts = Vec::with_capacity(blocks.len() + 1);
    let mut at = 0;
    for block in blocks {
        starts.push(at);
        at += super::lines(*block, seen).len() + 1;
    }
    starts.push(at);
    starts
}
