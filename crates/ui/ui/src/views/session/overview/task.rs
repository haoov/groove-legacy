//! What the overview shows of the task a session works: its properties in columns, its body.

use groove_types::{StatusIntent, Task};

use groove_ui_kit::base::style::Role;

/// Each property the task has a value for: its name, its value, the role it reads in.
pub(super) fn said(task: &Task) -> Vec<(&'static str, String, Role)> {
    let dates = match (task.dates.start, task.dates.due) {
        (Some(start), Some(due)) => Some(format!("{start} → {due}")),
        (Some(start), None) => Some(format!("from {start}")),
        (None, Some(due)) => Some(format!("due {due}")),
        (None, None) => None,
    };
    let status = (!task.status.is_empty()).then(|| task.status.clone());
    let priority = task.priority.map(|one| one.label().to_string());
    [
        ("status", status, intended(task.intent)),
        ("priority", priority, Role::Text),
        ("dates", dates, Role::Text),
        ("hours", task.logged.map(hours), Role::Text),
    ]
    .into_iter()
    .filter_map(|(name, one, role)| one.map(|one| (name, one, role)))
    .collect()
}

/// A status's colour: blue in progress, green done, muted ready.
fn intended(intent: Option<StatusIntent>) -> Role {
    match intent {
        Some(StatusIntent::InProgress) => Role::Working,
        Some(StatusIntent::Done) => Role::Ok,
        Some(StatusIntent::Ready) => Role::Muted,
        None => Role::Text,
    }
}

fn hours(value: f32) -> String {
    format!("{value}h")
}
