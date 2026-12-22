//! A draft being typed in Settings: one row a field, then the row that sends it.

use crate::components::Input;
use groove_ui_kit::base::style::Role;

use super::super::draft::{Ask, Draft, asks};
use super::{Row, Section, stated};
use crate::grid::{Field as Typing, Typed};
use crate::hit::Target;

/// Each field of the draft as the row it is typed in.
pub(super) fn fields(draft: &Draft, section: Section) -> Vec<Row> {
    let fields = asks(draft.source).iter().zip(&draft.fields).enumerate();
    let row = |(at, (ask, field)): (usize, (&Ask, &Input))| {
        let typed = Typed {
            text: field.text().to_string(),
            hint: ask.hint,
            secret: ask.secret,
            caret: (draft.at == Some(at)).then(|| field.before().chars().count()),
            block: field.normal(),
            selected: field.selected().filter(|_| draft.at == Some(at)),
            target: Target::SettingsDraftField(at),
        };
        Row::new(section, ask.label, ask.hint, vec![Typing::Text(typed)])
    };
    fields.map(row).collect()
}

/// What sends the draft: `busy` while it is out, else what the last send came back with.
pub(super) fn sending(section: Section, busy: Option<&str>, refused: Option<&String>) -> Row {
    let (shown, role) = match (busy, refused) {
        (Some(busy), _) => (busy.to_string(), Role::Working),
        (None, Some(why)) => (why.clone(), Role::Bad),
        (None, None) => (String::new(), Role::Muted),
    };
    let act = busy
        .is_none()
        .then_some(("connect", Target::SettingsConnect));
    Row::new(section, "", "connect", stated(shown, role, act))
}
