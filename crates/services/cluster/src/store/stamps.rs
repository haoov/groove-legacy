//! Each read's revision: a number no change took before, moved only when that read changes.

use std::collections::BTreeMap;

use super::Store;

/// A revision no change in the process took before.
pub(super) fn tick() -> u64 {
    groove_types::Revision::next().get()
}

/// The revision of each key, none before its first change.
#[derive(Debug)]
pub struct Stamps<K> {
    held: BTreeMap<K, u64>,
}

impl<K> Default for Stamps<K> {
    fn default() -> Self {
        Self {
            held: BTreeMap::new(),
        }
    }
}

impl<K: Ord> Stamps<K> {
    pub(super) fn touch(&mut self, key: K) {
        self.held.insert(key, tick());
    }

    pub fn get<Q: Ord + ?Sized>(&self, key: &Q) -> u64
    where
        K: std::borrow::Borrow<Q>,
    {
        self.held.get(key).copied().unwrap_or_default()
    }
}

impl Store {
    /// The revisions of what `reader` follows, then of the reads made once in `context`.
    pub fn stamps(&self, reader: &str, context: &str) -> Vec<u64> {
        let follows = self.follows.read_by(reader);
        let followed = follows.map(|key| self.follows.get(key).map_or(0, |one| one.stamp));
        let trees = self.trees.read_by(reader).map(|app| self.trees.stamp(app));
        let once = [
            self.follows.once(context),
            self.windows.stamp(context),
            self.revisions.stamp(context),
            self.discovered,
        ];
        followed.chain(trees).chain(once).collect()
    }
}
