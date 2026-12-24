//! Skill list of a shipped session. SIMULATOR SCENARIO DATA, not a native claim.
//!
//! Wrath and the Vanilla clients share the rows of the list. The ranks do not follow
//! a later level change.

use crate::lua_api::globals::real::legacy_skills::Skill;

#[cfg(vanilla_client_api)]
use super::SimState;
#[cfg(vanilla_client_api)]
use crate::c_api::helpers::csv_fields;
#[cfg(vanilla_client_api)]
use crate::lua_api::globals::unit_stats::weapon_skill::weapon_line_name;

/// Names and descriptions of the weapon and defense lines of client build 1.15.9.70003.
#[cfg(vanilla_client_api)]
const SKILL_LINES: &str = include_str!("../../../../data/db2/era-1.15.9.70003/SkillLine.csv");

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

#[cfg(vanilla_client_api)]
impl SimState {
    /// Defense, Unarmed and the skill of each equipped weapon, at the cap of the level.
    pub(super) fn seed_vanilla_skills(&mut self) {
        let cap = self.player.level * 5;
        let mut names = vec!["Defense", "Unarmed"];
        names.extend(self.equipped_weapon_lines());
        names.sort_unstable();
        names.dedup();
        let rows = names
            .into_iter()
            .map(|name| skill(name, cap, cap, client_description(name)));
        self.wrath_legacy.skills = std::iter::once(header("Weapon Skills"))
            .chain(rows)
            .collect();
    }

    /// Skill lines of the weapons in the main hand, off hand and ranged slots.
    fn equipped_weapon_lines(&self) -> impl Iterator<Item = &'static str> {
        const WEAPON_SLOTS: [i32; 3] = [16, 17, 18];
        const WEAPON_CLASS: u8 = 2;
        WEAPON_SLOTS
            .into_iter()
            .filter_map(|slot| self.player.equipped_items.get(&slot))
            .filter_map(|equipped| self.item_kind(equipped.item_id))
            .filter(|kind| kind.class == WEAPON_CLASS)
            .filter_map(|kind| weapon_line_name(kind.subclass))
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
