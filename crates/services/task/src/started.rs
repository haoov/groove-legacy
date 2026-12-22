//! When each task started: its source's Start date, else the day its first session opened.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use groove_types::{Day, ExternalId};

use crate::State;

impl State {
    /// The Start the source left out, filled from the task's first session.
    pub fn started(&mut self, started: impl IntoIterator<Item = (ExternalId, Day)>) {
        let mut first: BTreeMap<ExternalId, Day> = BTreeMap::new();
        for (task, day) in started {
            first
                .entry(task)
                .and_modify(|held| *held = (*held).min(day))
                .or_insert(day);
        }
        for task in self.tasks.iter_mut() {
            task.dates.start = task
                .dates
                .start
                .or_else(|| first.get(&task.external_id).copied());
        }
    }
}
