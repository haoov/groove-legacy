//! What each of the finder's sources picked lately, kept while Groove runs.

use super::Source;

/// Each source's picks, newest first.
pub type Recent = std::collections::BTreeMap<Source, Vec<String>>;

const KEPT: usize = 8;

/// `key` picked on `source`: first among its recent picks.
pub fn remember(recent: &mut Recent, source: Source, key: &str) {
    let kept = recent.entry(source).or_default();
    kept.retain(|one| one != key);
    kept.insert(0, key.to_string());
    kept.truncate(KEPT);
}
