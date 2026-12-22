//! What a click on Settings does, from opening it to signing in.

use groove_controllers::config_service::SignIn;
use groove_controllers::{AppState, Command, agent, config};

use crate::hit::{Hits, Target};
use crate::keymap;
use crate::views::settings::Draft;
use crate::views::settings::rows::choices;
use crate::{Asking, Corner, Menu, Of, Overlay, Ui};

pub(super) fn acted(
    target: &Target,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
) -> Option<Vec<Command>> {
    let asked = match target {
        Target::SettingsPick(source, slot) => {
            let under = hits.rect_of(target)?;
            ui.overlay = Some(Overlay::Menu(Menu {
                at: (under.x, under.bottom()),
                corner: Corner::TopLeft,
                opened: Default::default(),
                acts: Vec::new(),
                of: Of::Mapping(choices(app, *source, *slot)),
            }));
            return Some(Vec::new());
        }
        Target::ClusterHue(context) => {
            let under = hits.rect_of(target)?;
            ui.overlay = Some(Overlay::Menu(Menu {
                at: (under.x, under.bottom()),
                corner: Corner::TopLeft,
                opened: Default::default(),
                acts: Vec::new(),
                of: Of::Hues(context.clone()),
            }));
            return Some(Vec::new());
        }
        Target::SettingsBind(action) => {
            ui.settings.form.binding = Some(*action);
            return Some(Vec::new());
        }
        Target::SettingsUnbind(action) => {
            config::Command::Rebind(keymap::reset(app.config.config.as_ref(), *action))
        }
        Target::SettingsPanel => return Some(Vec::new()),
        Target::SettingsCheck => config::Command::CheckEnvironment,
        Target::SettingsLogin => login(SignIn::Claude),
        Target::SettingsLoginEnd => config::Command::EndLogin,
        _ => {
            let picked = sourced(target, ui).or_else(|| skilled(target, ui));
            let picked = picked.or_else(|| super::clusters::acted(target));
            return picked.or_else(|| chosen(target, ui));
        }
    };
    Some(vec![Command::Config(asked)])
}

/// A click outside Settings' panel closes it; outside the board's, the board.
pub(super) fn outside(
    ui: &mut Ui,
    hits: &Hits,
    (target, x, y): (&Option<Target>, f32, f32),
) -> Option<Vec<Command>> {
    let panel = hits.rect_of(&Target::SettingsPanel);
    if ui.settings.open && !panel.is_some_and(|one| one.contains(x, y)) {
        return Some(ui.close_settings());
    }
    let board = ui.board.open && ui.overlay.is_none() && !ui.settings.open;
    (board && !super::board::inside(target)).then(|| {
        ui.board.open = false;
        Vec::new()
    })
}

/// That CLI's login, on a terminal of the agent's first size.
fn login(to: SignIn) -> config::Command {
    let (cols, rows) = groove_controllers::session::FIRST_SIZE;
    config::Command::Login { to, cols, rows }
}

/// A task source turned on through its fields, or asked off in the popup.
fn sourced(target: &Target, ui: &mut Ui) -> Option<Vec<Command>> {
    let asked = match target {
        Target::SettingsTurnOff(source) => Some(Asking::TurnOff(*source)),
        Target::SettingsUnshare => Some(Asking::Unshare),
        _ => None,
    };
    if let Some(asked) = asked {
        ui.ask(asked);
        return Some(Vec::new());
    }
    let settings = &mut ui.settings;
    match target {
        Target::SettingsTurnOn(source) => {
            settings.form.draft = Some(Draft::of(*source));
            settings.typing = false;
        }
        Target::SettingsDraftField(at) => {
            settings.typing = false;
            if let Some(draft) = settings.form.draft.as_mut() {
                draft.at = Some(*at);
            }
        }
        Target::SettingsConnect => {
            let draft = settings.form.draft.as_mut()?;
            draft.at = None;
            return Some(vec![draft.command()]);
        }
        Target::SettingsDraftCancel => settings.form.draft = None,
        Target::SettingsShare => {
            settings.form.draft = Some(Draft::shared());
            settings.typing = false;
        }
        _ => return None,
    }
    Some(Vec::new())
}

fn chosen(target: &Target, ui: &mut Ui) -> Option<Vec<Command>> {
    let settings = &mut ui.settings;
    match target {
        Target::SettingsSection(section) => {
            settings.form.section = *section;
            settings.place = crate::grid::Place::default();
            settings.form.search.clear();
            settings.typing = false;
        }
        Target::SettingsSearch => {
            settings.typing = true;
            if let Some(draft) = settings.form.draft.as_mut() {
                draft.at = None;
            }
        }
        Target::Login => settings.typing = false,
        Target::SetPreference(one) => {
            let set = config::Command::SetPreference(one.clone());
            return Some(vec![Command::Config(set)]);
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// A skill switched, or one of the user's own asked deleted in the popup.
fn skilled(target: &Target, ui: &mut Ui) -> Option<Vec<Command>> {
    let asked = match target {
        Target::SkillSwitch(id, on) => agent::Command::SwitchSkill {
            id: id.clone(),
            on: *on,
        },
        Target::SkillDelete(id) => {
            ui.ask(Asking::DeleteSkill(id.clone()));
            return Some(Vec::new());
        }
        _ => return None,
    };
    Some(vec![Command::Agent(asked)])
}
