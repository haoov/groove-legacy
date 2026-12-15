//! The agent's words laid on the grid once per text and width, kept across frames.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use groove_ui_kit::markdown::{Row as Prose, compact};

use crate::views::session::agent_pane::grid::GUTTER;

pub(crate) type Rows = Rc<Vec<Prose>>;

/// How many laid-out texts the cache keeps before it starts again.
const KEPT: usize = 4096;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Said {
    kept: RefCell<HashMap<(u64, usize), Rows>>,
}

impl Said {
    pub(crate) fn of(&self, text: &str, cols: usize) -> Rows {
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let key = (hasher.finish(), cols);
        let mut kept = self.kept.borrow_mut();
        if let Some(rows) = kept.get(&key) {
            return rows.clone();
        }
        if kept.len() >= KEPT {
            kept.clear();
        }
        let laid = compact(text, cols);
        let rows: Rows = Rc::new(laid.iter().flat_map(|one| broken(one, cols)).collect());
        kept.insert(key, rows.clone());
        rows
    }
}

/// A code row longer than the column, broken into rows that fit; any other row as it is.
fn broken(row: &Prose, cols: usize) -> Vec<Prose> {
    let room = cols.saturating_sub(row.depth * GUTTER + 1).max(1);
    let [span] = &row.spans[..] else {
        return vec![row.clone()];
    };
    let chars: Vec<char> = span.text.chars().collect();
    if !row.code || chars.len() <= room {
        return vec![row.clone()];
    }
    let piece = |part: &[char]| Prose {
        spans: vec![groove_ui_kit::markdown::parse::Span {
            text: part.iter().collect(),
            ..span.clone()
        }],
        ..row.clone()
    };
    chars.chunks(room).map(piece).collect()
}
