//! What a `SKILL.md` says about itself: its front matter, one line a field.

use groove_types::front_matter::{field, listed, split};
use groove_types::{Skill, Timestamp};

/// One skill as its file describes it; its directory is its identity, never `name:`.
pub(crate) fn skill(
    plugin: &str,
    name: &str,
    body: &str,
    editable: bool,
    changed_at: Timestamp,
) -> Skill {
    let front = split(body).map_or("", |(front, _)| front);
    Skill {
        id: format!("{plugin}:{name}"),
        plugin: plugin.to_string(),
        name: name.to_string(),
        description: field(front, "description").unwrap_or_default(),
        hint: field(front, "groove-hint").unwrap_or_default(),
        label: field(front, "groove-label").unwrap_or_else(|| name.replace('-', " ")),
        bound: bound(field(front, "groove-task").as_deref()),
        resources: listed(field(front, "groove-resources").as_deref())
            .into_iter()
            .map(|one| one.to_ascii_lowercase())
            .collect(),
        editable,
        enabled: true,
        changed_at,
    }
}

/// `bound` or `unbound`; any other word offers it everywhere.
fn bound(said: Option<&str>) -> Option<bool> {
    match said.map(|one| one.trim().to_ascii_lowercase()).as_deref() {
        Some("bound") => Some(true),
        Some("unbound") => Some(false),
        _ => None,
    }
}
