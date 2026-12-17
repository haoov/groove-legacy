//! The keys a region hears, as the `?` popup lists them: its NORMAL keys, then its chords.

use super::{BARE, Keymap, Ring, TABLE};
use crate::keymode::Region;

/// One line of the popup.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub group: &'static str,
    pub keys: String,
    pub label: &'static str,
}

/// Every key `region` hears whose keys or words hold `filter`, grouped in order.
pub fn listed(region: Region, keymap: &Keymap, filter: &str) -> Vec<Line> {
    let bare = BARE.iter().filter(|one| one.regions.contains(&region));
    let mut lines: Vec<Line> = bare
        .map(|one| Line {
            group: one.group,
            keys: one.shown.to_string(),
            label: one.label,
        })
        .collect();
    let own = ring_of(region);
    let heard = TABLE
        .iter()
        .filter(|spec| spec.ring == Ring::App || Some(spec.ring) == own);
    lines.extend(heard.filter_map(|spec| {
        Some(Line {
            group: spec.group,
            keys: keymap.label(spec.action)?,
            label: spec.label,
        })
    }));
    let filter = filter.to_lowercase();
    let held = |line: &Line| {
        line.keys.to_lowercase().contains(&filter) || line.label.to_lowercase().contains(&filter)
    };
    let mut kept: Vec<Line> = lines.into_iter().filter(held).collect();
    let groups: Vec<&str> = kept.iter().map(|one| one.group).collect();
    let first = |group: &str| groups.iter().position(|one| *one == group);
    kept.sort_by_key(|one| first(one.group));
    kept
}

/// The chords a region hears besides the app's own.
fn ring_of(region: Region) -> Option<Ring> {
    match region {
        Region::Code => Some(Ring::Code),
        Region::Terminal => Some(Ring::Terminal),
        Region::Rail | Region::Sidebar | Region::Table => Some(Ring::List),
        Region::Chat | Region::Forge | Region::Overview | Region::Object | Region::Reading => None,
    }
}
