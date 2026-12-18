//! Settings › Appearance: the theme, the two font families and the three sizes.

use groove_controllers::config_service::Preference;
use groove_controllers::{Command, config};
use groove_types::{FontFamily, ThemeName};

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
    let mocha = Target::SetPreference(Preference::Theme(ThemeName::Mocha));
    let at = hits.rect_of(&mocha).expect("mocha's word");
    let asked = click(at, &mut ui, &app, &hits);
    let set = config::Command::SetPreference(Preference::Theme(ThemeName::Mocha));
    assert_eq!(asked, [Command::Config(set)]);
}

#[test]
fn appearance_offers_every_mono_family_and_a_click_picks_one() {
    let (app, mut ui) = opened();
    ui.settings.form.section = crate::views::settings::Section::Appearance;
    let (texts, hits) = drawn(&app, &ui);
    for one in FontFamily::ALL {
        let label = one.label().to_uppercase();
        assert!(texts.contains(&label), "{one:?}: {texts:?}");
    }
    let lilex = Preference::MonoFamily(FontFamily::Lilex);
    let at = hits
        .rect_of(&Target::SetPreference(lilex.clone()))
        .expect("lilex's word on the mono font");
    let asked = click(at, &mut ui, &app, &hits);
    let set = config::Command::SetPreference(lilex);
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
