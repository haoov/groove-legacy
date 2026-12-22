//! Each read's revision: a number no change took before, moved only when that read changes.

use std::collections::BTreeMap;

use super::Store;
use super::follows::Named;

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
    /// The revisions of what `reader` follows, then of the reads made once of `object` and `release`.
    pub fn stamps(&self, reader: &str, (object, release): (&Named, Option<&Named>)) -> Vec<u64> {
        let follows = self.follows.read_by(reader);
        let followed = follows.map(|key| self.follows.get(key).map_or(0, |one| one.stamp));
        let once = [
            self.follows.once(object),
            release.map_or(0, |one| self.follows.once(one)),
            self.windows.stamp(object),
            self.revisions.stamp(object),
            self.discovered,
        ];
        followed.chain(once).collect()
    }

    /// The revisions of the health reads of the Applications `reader` follows.
    pub fn trees(&self, reader: &str) -> Vec<u64> {
        let trees = self.trees.read_by(reader);
        trees.map(|app| self.trees.stamp(app)).collect()
    }
}
