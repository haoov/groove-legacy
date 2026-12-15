//! Where each block's rows start, kept across frames until what lays them out changes.

use std::cell::RefCell;
use std::rc::Rc;

pub(crate) type Starts = Rc<Vec<usize>>;

/// The starts last counted, under the key they were counted for.
#[derive(Debug, Clone, PartialEq)]
pub struct Counted<K> {
    kept: RefCell<Option<(K, Starts)>>,
}

impl<K> Default for Counted<K> {
    fn default() -> Self {
        Self {
            kept: RefCell::new(None),
        }
    }
}

impl<K: PartialEq> Counted<K> {
    /// The starts kept for `key`, or `count`'s, kept in their place.
    pub(crate) fn of(&self, key: K, count: impl FnOnce() -> Vec<usize>) -> Starts {
        let mut kept = self.kept.borrow_mut();
        if let Some((was, starts)) = kept.as_ref()
            && *was == key
        {
            return starts.clone();
        }
        let starts: Starts = Rc::new(count());
        *kept = Some((key, starts.clone()));
        starts
    }
}
