//! Settings › Appearance: the theme and the size.

use groove_controllers::config_service::Preference;
use groove_controllers::{Command, config};
use groove_types::ThemeName;

use super::drawn;
use super::settings::opened;
use super::*;
use crate::hit::Target;

#[test]
fn appearance_offers_every_theme_and_a_click_picks_one() {
    let (app, mut ui) = opened();
    ui.settings.form.section = crate::views::settings::Section::Appearance;
    let (texts, hits) = drawn(&app, &ui);
    for one in ThemeName::ALL {
        let label = one.label().to_uppercase();
        assert!(texts.contains(&label), "{one:?}: {texts:?}");
    }
    let retro = Target::SetPreference(Preference::Theme(ThemeName::Retro));
    let at = hits.rect_of(&retro).expect("retro's word");
    let asked = click(at, &mut ui, &app, &hits);
    let set = config::Command::SetPreference(Preference::Theme(ThemeName::Retro));
    assert_eq!(asked, [Command::Config(set)]);
}

#[test]
fn one_size_draws_everything_and_a_step_up_asks_for_one_point_more() {
    let (app, mut ui) = opened();
    ui.settings.form.section = crate::views::settings::Section::Appearance;
    let (texts, hits) = drawn(&app, &ui);
    assert!(texts.iter().any(|t| t == "size"), "{texts:?}");
    let more = Preference::FontSize(app.config.text_size() + 1.0);
    let plus = hits
        .rect_of(&Target::SetPreference(more.clone()))
        .expect("the size's +");
    let asked = click(plus, &mut ui, &app, &hits);
    assert_eq!(
        asked,
        [Command::Config(config::Command::SetPreference(more))]
    );
}
