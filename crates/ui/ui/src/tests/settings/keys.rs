//! Settings from the keyboard: the sections stepped, a switch flipped, a field typed; a click outside.

use groove_controllers::config_service::Preference;
use groove_controllers::{AppState, Command, config};

use super::{Key, Modifiers, Ui, click, drawn, opened, press, typed};
use crate::views::settings::Section;

fn key(key: Key, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    press(key, Modifiers::default(), ui, app)
}

#[test]
fn l_on_the_sections_row_steps_to_the_next_section() {
    let (app, mut ui) = opened();
    key(Key::Char('g'), &mut ui, &app);
    key(Key::Char('l'), &mut ui, &app);
    assert_eq!(ui.settings.form.section, Section::Keymap);
    key(Key::Char('h'), &mut ui, &app);
    assert_eq!(ui.settings.form.section, Section::Preferences);
}

#[test]
fn enter_on_a_switch_walked_to_flips_it() {
    let (app, mut ui) = opened();
    ui.settings.form.section = Section::Appearance;
    let wrap = app
        .config
        .config
        .as_ref()
        .is_some_and(|one| one.ui.wrap_code);
    let flip = config::Command::SetPreference(Preference::WrapCode(!wrap));
    let flipped = (0..20).any(|_| {
        key(Key::Char('j'), &mut ui, &app);
        key(Key::Enter, &mut ui, &app) == [Command::Config(flip.clone())]
    });
    assert!(flipped, "a row of the pane flips the wrap");
}

#[test]
fn a_field_walked_to_takes_the_keys_and_a_secret_one_shows_only_dots() {
    let (app, mut ui) = opened();
    let app = crate::tests::agent::sourced(app, true, false);
    ui.settings.form.section = Section::Providers;
    let on = (0..20).any(|_| {
        key(Key::Char('j'), &mut ui, &app);
        key(Key::Enter, &mut ui, &app);
        ui.settings.form.draft.is_some()
    });
    assert!(on, "the switch turns Notion on");
    typed("ntn_secret", &mut ui, &app);
    let (texts, _) = drawn(&app, &ui);
    assert!(!texts.iter().any(|t| t.contains("ntn_secret")), "{texts:?}");
    assert!(
        texts.iter().any(|t| t.starts_with("••••••••••")),
        "{texts:?}"
    );
    key(Key::Escape, &mut ui, &app);
    key(Key::Escape, &mut ui, &app);
    let database = (0..4).any(|_| {
        key(Key::Char('j'), &mut ui, &app);
        key(Key::Enter, &mut ui, &app);
        let at = ui.settings.form.draft.as_ref().and_then(|one| one.at);
        if at != Some(1) {
            key(Key::Escape, &mut ui, &app);
            key(Key::Escape, &mut ui, &app);
        }
        at == Some(1)
    });
    assert!(database, "enter gives the database's field the keys");
    typed("DB", &mut ui, &app);
    let draft = ui.settings.form.draft.as_ref().expect("the draft");
    assert_eq!(draft.fields[1].text(), "DB");
}

#[test]
fn a_click_outside_the_panel_closes_settings() {
    let (app, mut ui) = opened();
    let (_, hits) = drawn(&app, &ui);
    let corner = groove_gfx::Rect::new(0.0, 0.0, 2.0, 2.0);
    click(corner, &mut ui, &app, &hits);
    assert!(!ui.settings.open);
}
