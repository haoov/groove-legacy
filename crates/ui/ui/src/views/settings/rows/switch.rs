//! A task source's first rows: on or off, and its fields while it is being turned on.

use groove_controllers::AppState;
use groove_types::ProviderId;
use groove_ui_kit::base::style::Role;

use super::super::SettingsUi;
use super::super::draft::Drafted;
use super::{Row, Section};
use crate::views::grid::Field;

const P: Section = Section::Providers;
use crate::hit::Target;

pub(super) fn switch(
    app: &AppState,
    settings: &SettingsUi,
    source: ProviderId,
    gaps: Option<usize>,
) -> Vec<Row> {
    if let Some(gaps) = gaps {
        return vec![turned_on(source, gaps)];
    }
    let drafted = Drafted::Source(source);
    let Some(draft) = settings
        .form
        .draft
        .as_ref()
        .filter(|one| one.source == drafted)
    else {
        return vec![toggled(false, Target::SettingsTurnOn(source), None, None)];
    };
    let said = Some(("turning on".to_string(), Role::Working));
    let mut out = vec![toggled(true, Target::SettingsDraftCancel, said, None)];
    out.extend(super::drafting::fields(draft, Section::Providers));
    out.push(sent(app));
    out
}

/// On, and how many gaps its mapping leaves; its toggle asks it off in the popup.
fn turned_on(source: ProviderId, gaps: usize) -> Row {
    let said = match gaps {
        0 => ("connected".to_string(), Role::Ok),
        1 => ("1 gap".to_string(), Role::Warn),
        n => (format!("{n} gaps"), Role::Warn),
    };
    toggled(true, Target::SettingsTurnOff(source), Some(said), None)
}

/// The source's row: its toggle, what it says beside it, and the action that answers.
fn toggled(
    on: bool,
    target: Target,
    said: Option<(String, Role)>,
    act: Option<(&'static str, Target)>,
) -> Row {
    Row::new(P, "source", "on off", switched((on, target), said, act))
}

/// A switch, what it says beside it, and the act that answers it.
pub(super) fn switched(
    (on, target): (bool, Target),
    said: Option<(String, Role)>,
    act: Option<(&'static str, Target)>,
) -> super::Value {
    let mut out = vec![Field::switch(on, target)];
    let (shown, role) = said.unwrap_or((String::new(), Role::Faint));
    if !shown.is_empty() || act.is_some() {
        out.push(Field::State {
            shown: shown.into(),
            role,
            act,
        });
    }
    out
}

/// What sends the fields, and what the last send came back with.
fn sent(app: &AppState) -> Row {
    let busy = app.config.connecting.map(|_| "connecting…");
    super::drafting::sending(Section::Providers, busy, app.config.refused.as_ref())
}
