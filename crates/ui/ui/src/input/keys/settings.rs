//! Settings holds the keyboard: the search, a source's field, a running sign-in, else its pane.

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use super::super::{Key, Modifiers};
use super::agent::encode;
use super::inputs::{escaped, typing};
use crate::Ui;
use crate::hit::Hits;
use crate::keymap::Keymap;
use crate::views::settings::{Draft, SettingsPane};

pub(super) fn in_settings(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let keymap = Keymap::of(app.config.config.as_ref());
    let settings = &mut ui.settings;
    if settings
        .form
        .draft
        .as_ref()
        .is_some_and(|one| one.at.is_some())
    {
        return settings
            .form
            .draft
            .as_mut()
            .map_or_else(Vec::new, |draft| in_draft((key, mods), draft, &keymap));
    }
    match (key, settings.typing) {
        (Key::Escape, true) if escaped(&mut settings.form.search) => {}
        (Key::Escape | Key::Enter, true) => settings.typing = false,
        (key, true) => {
            let took = typing((key, mods), &mut settings.form.search, &keymap);
            if took.changed {
                settings.place = Default::default();
            }
            return took.sent;
        }
        (key, false) if app.config.login.is_some() => {
            let Some(bytes) = encode(key, mods) else {
                return Vec::new();
            };
            let send = groove_controllers::config::Command::SendLogin { bytes };
            return vec![Command::Config(send)];
        }
        (Key::Escape, false) => return ui.close_settings(),
        (Key::Char('/'), false) => settings.typing = true,
        (key, false) if !mods.ctrl && !mods.alt => {
            let Some(act) = super::grid::bare(key) else {
                return Vec::new();
            };
            return super::grid::keyed::<SettingsPane>(act, ui, app, seen).unwrap_or_default();
        }
        _ => {}
    }
    Vec::new()
}

/// A source's fields: Tab to the next, Enter to connect, Esc to let go of them.
fn in_draft((key, mods): (Key, Modifiers), draft: &mut Draft, keymap: &Keymap) -> Vec<Command> {
    match key {
        Key::Escape if draft.focused().is_some_and(escaped) => {}
        Key::Escape => draft.at = None,
        Key::Tab => draft.next(),
        Key::Enter => {
            draft.at = None;
            return vec![draft.command()];
        }
        key => {
            if let Some(field) = draft.focused() {
                return typing((key, mods), field, keymap).sent;
            }
        }
    }
    Vec::new()
}
