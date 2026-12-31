//! The race, ability, skill and reputation rows of an item tooltip, and the state of the player that
//! colors them. See `docs/specs/tooltip-item-requirement-rows.md`.

use super::builders::format_text;
use super::item_detail_lines::{append_requirement, required_text};
use crate::lua_api::SimState;
use crate::lua_api::globals::profession_data::skill_lines::{find_line, line_rank};
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::use_requirements::{
    AbilityRequirement, AllowedRaces, SkillRequirement, StandingRequirement, races,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// INFERRED: the standing with a faction that the player has not met.
const NEUTRAL: i32 = 4;

pub(super) fn append_races_line(
    state: &mut LuaState,
    tooltip: Val,
    allowed: &AllowedRaces,
) -> LuaResult<()> {
    let is_met = allows_player(&*borrow_state(state)?, allowed);
    let text = match allowed {
        AllowedRaces::Side { by_flag: true, .. } if is_met => return Ok(()),
        AllowedRaces::Side { faction, .. } => {
            required_text(state, &format!("ITEM_REQ_{}", faction.to_uppercase()))?
        }
        AllowedRaces::Mask(mask) => {
            named_text(state, "ITEM_RACES_ALLOWED", &race_names(*mask), None)?
        }
    };
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

/// Each name once: some races have a bit for each side. INFERRED: the client lists each record that
/// passes, and which of two records with one name passes is UNKNOWN (clean room answer 627).
fn race_names(mask: u64) -> String {
    let mut names: Vec<_> = Vec::new();
    for race in races().filter(|race| mask & (1 << race.bit) != 0) {
        if !names.contains(&race.name) {
            names.push(race.name);
        }
    }
    names.join(", ")
}

fn allows_player(sim: &SimState, allowed: &AllowedRaces) -> bool {
    let faction = sim.player.faction();
    let mask = match allowed {
        AllowedRaces::Side { faction: side, .. } => return *side == faction,
        AllowedRaces::Mask(mask) => mask,
    };
    let name = crate::lua_api::game_data::RACE_DATA
        .get(sim.player.race_index)
        .map(|race| race.0);
    races()
        .filter(|race| Some(race.name) == name)
        .filter(|race| race.faction.is_none_or(|side| side == faction))
        .any(|race| mask & (1 << race.bit) != 0)
}

pub(super) fn append_ability_line(
    state: &mut LuaState,
    tooltip: Val,
    ability: &AbilityRequirement,
) -> LuaResult<()> {
    let is_met = has_ability(&*borrow_state(state)?, ability);
    let text = named_text(state, "ITEM_REQ_SKILL", ability.name, None)?;
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

/// INFERRED: a riding spell follows the riding skill, which the simulator has in the place of the spells.
fn has_ability(sim: &SimState, ability: &AbilityRequirement) -> bool {
    let can_ride = ability
        .riding_skill
        .is_some_and(|needed| has_riding_skill(sim, needed));
    can_ride || player_knows_spell(sim, ability.spell)
}

fn has_riding_skill(sim: &SimState, needed: u32) -> bool {
    let skill = sim.player.movement.riding_skill;
    skill.is_none_or(|skill| skill >= needed)
}

pub(super) fn append_skill_line(
    state: &mut LuaState,
    tooltip: Val,
    skill: &SkillRequirement,
) -> LuaResult<()> {
    let is_met = has_skill(&*borrow_state(state)?, skill);
    let text = skill_text(state, skill, ["ITEM_REQ_SKILL", "ITEM_MIN_SKILL"])?;
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

/// The first global string has only the name of the skill, for rank 0; the second one also the rank.
pub(super) fn skill_text(
    state: &mut LuaState,
    skill: &SkillRequirement,
    [name_only, with_rank]: [&str; 2],
) -> LuaResult<String> {
    if skill.rank != 0 {
        named_text(state, with_rank, skill.name, Some(skill.rank))
    } else {
        named_text(state, name_only, skill.name, None)
    }
}

fn named_text(state: &mut LuaState, key: &str, name: &str, rank: Option<u32>) -> LuaResult<String> {
    let format = required_text(state, key)?;
    let mut values = vec![create_string(state, name)];
    values.extend(rank.map(|rank| Val::Num(f64::from(rank))));
    format_text(state, &format, &values)
}

/// A skill that the player does not have is not met, also for rank 0 (VERIFIED, clean room answer 627).
pub(super) fn has_skill(sim: &SimState, skill: &SkillRequirement) -> bool {
    if skill.is_riding {
        return has_riding_skill(sim, skill.rank.max(1));
    }
    let rank = listed_rank(sim, skill).or_else(|| profession_rank(sim, skill.line));
    rank.is_some_and(|rank| i64::from(rank) >= i64::from(skill.rank))
}

/// The rank in the skill list of the character.
#[cfg(ptr_forever_api)]
fn listed_rank(sim: &SimState, skill: &SkillRequirement) -> Option<i32> {
    let mut lines = sim.skill_info.lines.iter();
    let line = lines.find(|line| u32::try_from(line.id) == Ok(skill.line))?;
    Some(line.rank)
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn listed_rank(sim: &SimState, skill: &SkillRequirement) -> Option<i32> {
    let mut skills = sim.wrath_legacy.skills.iter();
    let listed = skills.find(|listed| !listed.is_header && listed.name == skill.name)?;
    Some(listed.rank)
}

/// Retail and Mists have no list; their professions are the only skills with a rank.
#[cfg(any(feature = "client-retail", feature = "client-mists"))]
fn listed_rank(_: &SimState, _: &SkillRequirement) -> Option<i32> {
    None
}

/// `None` for a line that is no profession, or that the player has unlearned.
fn profession_rank(sim: &SimState, line: u32) -> Option<i32> {
    let line = find_line(i32::try_from(line).ok()?)?;
    let unlearned = &sim.crafting.unlearned_profession_ids;
    let is_learned = !unlearned.contains(&line.base.skill_line_id);
    is_learned.then(|| line_rank(&sim.crafting, line.id).current)
}

pub(super) fn append_standing_line(
    state: &mut LuaState,
    tooltip: Val,
    needed: &StandingRequirement,
) -> LuaResult<()> {
    let current = standing_with(&*borrow_state(state)?, needed.faction);
    let label = format!("FACTION_STANDING_LABEL{}", needed.standing);
    let label = required_text(state, &label)?;
    let format = required_text(state, "ITEM_REQ_REPUTATION")?;
    let values = [needed.name, &label].map(|text| create_string(state, text));
    let text = format_text(state, &format, &values)?;
    let is_met = i64::from(current) >= i64::from(needed.standing);
    append_requirement(state, tooltip, &text, is_met);
    Ok(())
}

/// Each client fills one of the two lists.
fn standing_with(sim: &SimState, faction: u32) -> i32 {
    let modern = sim.reputation.factions.iter();
    let modern = modern.map(|row| (u32::try_from(row.faction_id).ok(), row.reaction));
    let classic = sim.factions.iter();
    let classic = classic.map(|row| (Some(row.faction_id), row.standing));
    modern
        .chain(classic)
        .find(|(id, _)| *id == Some(faction))
        .map_or(NEUTRAL, |(_, standing)| standing)
}
