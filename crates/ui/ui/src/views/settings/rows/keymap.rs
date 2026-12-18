//! The Keymap section's rows: each action under its group, its chords as the button that rebinds it.

use groove_controllers::AppState;
use groove_ui_kit::base::style::Role;

use super::super::SettingsUi;
use super::{Row, Section};
use crate::hit::Target;
use crate::keymap::{Keymap, TABLE, rebinds};
use crate::views::grid::Field;

pub(super) fn keymap(app: &AppState, settings: &SettingsUi) -> Vec<Row> {
    let config = app.config.config.as_ref();
    let keymap = Keymap::of(config);
    let row = |spec: &crate::keymap::Spec| {
        let chords: Vec<String> = keymap
            .chords(spec.action)
            .iter()
            .map(ToString::to_string)
            .collect();
        let (shown, role) = match (
            settings.form.binding == Some(spec.action),
            chords.is_empty(),
        ) {
            (true, _) => ("press a chord · esc".to_string(), Role::Working),
            (false, true) => ("unbound".to_string(), Role::Muted),
            (false, false) => (chords.join(" · "), Role::Text),
        };
        let unbind = ("reset", Target::SettingsUnbind(spec.action));
        let reset = rebinds(config, spec.action).then_some(unbind);
        Row {
            section: Section::Keymap,
            group: spec.group,
            label: spec.label.into(),
            words: spec.id,
            value: picked((shown, role), Target::SettingsBind(spec.action), reset),
        }
    };
    TABLE.iter().map(row).collect()
}

/// A value as what picks another, and the act beside it.
fn picked(
    (shown, role): (String, Role),
    target: Target,
    act: Option<(&'static str, Target)>,
) -> super::Value {
    let mut out = vec![Field::Pick {
        shown,
        role,
        target,
    }];
    out.extend(act.map(|(word, target)| Field::act(word, target)));
    out
}
