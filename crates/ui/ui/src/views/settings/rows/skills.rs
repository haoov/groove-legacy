//! The Agent section's skills: the core ones always on, the user's own and the shared ones switchable.

use groove_controllers::AppState;
use groove_controllers::skill_service::skills::{CORE, USER};
use groove_types::Skill;

use super::{Row, Section, grouped};
use crate::hit::Target;
use crate::views::grid::Field;
use groove_ui_kit::base::style::Role;

pub(super) fn skills(app: &AppState) -> Vec<Row> {
    let of = |plugin: fn(&str) -> bool| -> Vec<Row> {
        let held = app.skill.skills.iter().filter(|one| plugin(&one.plugin));
        held.map(row).collect()
    };
    let mut out = grouped("Core skills", of(|plugin| plugin == CORE));
    out.extend(grouped("Your skills", of(|plugin| plugin == USER)));
    if app.skill.shared.is_some() {
        out.extend(grouped(
            "Shared skills",
            of(|plugin| plugin != CORE && plugin != USER),
        ));
    }
    out
}

fn row(one: &Skill) -> Row {
    let said = match one.hint.is_empty() {
        true => one.description.clone(),
        false => one.hint.clone(),
    };
    let id = one.id.clone();
    let mut value = vec![match one.plugin != CORE {
        true => Field::switch(one.enabled, Target::SkillSwitch(id.clone(), !one.enabled)),
        false => Field::state("always", Role::Faint),
    }];
    if one.editable {
        value.push(Field::act("delete", Target::SkillDelete(id)));
    }
    value.push(Field::state(said, Role::Faint));
    Row::new(Section::Agent, one.id.clone(), "skill skills plugin", value)
}
