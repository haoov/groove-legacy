//! A value's state, unique in the process: a view keeps what it laid out until it changes.

use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

static LAST: AtomicU64 = AtomicU64::new(0);

/// Two values never compare unequal for their revisions alone.
#[derive(Debug, Clone, Copy)]
pub struct Revision(u64);

impl Revision {
    /// A revision no value took before.
    pub fn next() -> Self {
        Self(LAST.fetch_add(1, Ordering::Relaxed) + 1)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl Default for Revision {
    fn default() -> Self {
        Self::next()
    }
}

impl PartialEq for Revision {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Revision {}

/// A value that takes a new revision each time it is reached mutably.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stamped<T> {
    value: T,
    revision: Revision,
}

impl<T> Stamped<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            revision: Revision::next(),
        }
    }

    /// The revision it took at its last change.
    pub fn stamp(&self) -> u64 {
        self.revision.get()
    }

    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<A, T: FromIterator<A>> FromIterator<A> for Stamped<T> {
    fn from_iter<I: IntoIterator<Item = A>>(iter: I) -> Self {
        Self::new(iter.into_iter().collect())
    }
}

impl<T> From<T> for Stamped<T> {
    fn from(value: T) -> Self {
        Self::new(value)
    }
}

impl<T> Deref for Stamped<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.value
    }
}

impl<T> DerefMut for Stamped<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.revision = Revision::next();
        &mut self.value
    }
}

impl<T: Serialize> Serialize for Stamped<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.value.serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Stamped<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}
