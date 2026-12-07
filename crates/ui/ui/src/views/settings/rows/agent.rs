//! The Agent section's rows: the shared knowledge and the skills.

use groove_controllers::AppState;

use super::super::SettingsUi;
use super::Row;
use super::shared::shared;

pub(super) fn agent(app: &AppState, settings: &SettingsUi) -> Vec<Row> {
    let mut out = shared(app, settings);
    out.extend(super::skills::skills(app, settings));
    out
}
