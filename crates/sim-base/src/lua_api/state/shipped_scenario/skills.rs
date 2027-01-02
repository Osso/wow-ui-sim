//! Skill list of a shipped session. SIMULATOR SCENARIO DATA, not a native claim.
//!
//! Wrath, Mists and the Vanilla clients share the rows of the list. Mists has no weapon and
//! defense skills. The ranks do not follow a later level change.

use crate::c_api::profession_catalog;
use crate::lua_api::globals::profession_data::PROFESSIONS;
use crate::lua_api::globals::real::legacy_skills::Skill;

#[cfg(vanilla_client_api)]
use super::SimState;
#[cfg(vanilla_client_api)]
use crate::c_api::helpers::csv_fields;
#[cfg(vanilla_client_api)]
use crate::lua_api::globals::unit_stats::weapon_skill::slot_line;

/// Names and descriptions of the weapon and defense lines of client build 1.15.9.70003.
#[cfg(vanilla_client_api)]
const SKILL_LINES: &str =
    include_str!("../../../../../../data/blizzard/db2/era-1.15.9.70003/SkillLine.csv");

pub(super) fn header(name: &str) -> Skill {
    Skill {
        name: name.into(),
        is_header: true,
        is_expanded: true,
        ..Skill::default()
    }
}

pub(super) fn skill(name: &str, rank: i32, max_rank: i32, description: &str) -> Skill {
    Skill {
        name: name.into(),
        rank,
        max_rank,
        description: description.into(),
        ..Skill::default()
    }
}

/// The header "Professions" and the professions of the character, which can be unlearned.
/// INFERRED: the group is above the weapon skills.
pub(super) fn professions() -> impl Iterator<Item = Skill> {
    let rows = PROFESSIONS.iter().filter_map(|profession| {
        let line = profession_catalog::profession(profession.skill_line_id as u32)?;
        Some(Skill {
            abandonable: true,
            profession: Some(profession.skill_line_id),
            ..skill(line.name, 0, 0, line.description)
        })
    });
    std::iter::once(header("Professions")).chain(rows)
}

#[cfg(vanilla_client_api)]
impl SimState {
    /// Defense, Unarmed and the skill of each equipped weapon, at the cap of the level.
    pub(super) fn seed_vanilla_skills(&mut self) {
        let cap = self.player.level * 5;
        let mut names = vec!["Defense", "Unarmed"];
        names.extend(
            [16, 17, 18]
                .into_iter()
                .filter_map(|slot| slot_line(self, slot, None)),
        );
        names.sort_unstable();
        names.dedup();
        let rows = names
            .into_iter()
            .map(|name| skill(name, cap, cap, client_description(name)));
        self.wrath_legacy.skills = professions()
            .chain(std::iter::once(header("Weapon Skills")))
            .chain(rows)
            .collect();
    }
}

/// `Description_lang` of the line with this `DisplayName_lang`.
#[cfg(vanilla_client_api)]
fn client_description(name: &str) -> &'static str {
    SKILL_LINES
        .lines()
        .skip(1)
        .map(csv_fields)
        .find(|fields| fields[0].trim_matches('"') == name)
        .map(|fields| fields[2].trim_matches('"'))
        .expect("the client table has each seeded skill line")
}
