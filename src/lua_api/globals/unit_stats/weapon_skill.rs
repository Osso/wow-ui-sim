//! `UnitAttackBothHands(unit)` and `UnitDefense(unit)` of the Classic clients.
//!
//! VERIFIED for Mists, INFERRED for Wrath, Era and Anniversary: the values, their
//! floor, the unit filter and the usage errors. See
//! `docs/specs/weapon-defense-skills.md`.

use super::pet_stats;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::{SEEDED_LOCAL_CHARACTER_GUID, SimState};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const MAIN_HAND_SLOT: i32 = 16;
const OFF_HAND_SLOT: i32 = 17;
const RANGED_SLOT: i32 = 18;
const UNARMED: &str = "Unarmed";

#[derive(Clone, Copy, Default)]
struct SkillValue {
    base: i32,
    modifier: i32,
}

/// Main hand, off hand and ranged weapon, each as base and modifier.
pub(super) fn unit_attack_both_hands(state: &mut LuaState) -> LuaResult<u32> {
    let unit = required_unit(state, "Usage: UnitAttackBothHands(\"unit\")")?;
    let values = {
        let sim = borrow_state(state)?;
        unit_skills(&sim, &unit, player_attack_skills)
    };
    Ok(push_skills(state, &values))
}

/// Base and modifier. The defense rating term is 0: the sim has no defense rating.
pub(super) fn unit_defense(state: &mut LuaState) -> LuaResult<u32> {
    let unit = required_unit(state, "Usage: UnitDefense(\"unit\")")?;
    let values = {
        let sim = borrow_state(state)?;
        unit_skills(&sim, &unit, |sim| [line_value(sim, Some("Defense"))])
    };
    Ok(push_skills(state, &values))
}

/// A number is a unit token that names no unit.
fn required_unit(state: &LuaState, usage: &str) -> LuaResult<String> {
    match stack_val(state, 1) {
        value @ Val::Str(_) => Ok(val_to_string(state, value).unwrap_or_default()),
        Val::Num(number) => Ok(number.to_string()),
        _ => Err(rilua::runtime_error(usage)),
    }
}

/// Only the player and the pet of the player have values. All other units have zeros.
/// The unit decides, not the token: a target or a focus can be the player or the pet.
fn unit_skills<const N: usize>(
    sim: &SimState,
    unit: &str,
    player: impl FnOnce(&SimState) -> [SkillValue; N],
) -> [SkillValue; N] {
    let guid = existing_guid_for_unit(sim, unit);
    if is_present_pet(sim, unit, guid.as_deref()) {
        let base = (pet_stats(sim).level * 5).max(0);
        [SkillValue { base, modifier: 0 }; N]
    } else if guid.as_deref() == Some(SEEDED_LOCAL_CHARACTER_GUID) {
        player(sim)
    } else {
        [SkillValue::default(); N]
    }
}

/// The pet of the simulator has a GUID only when the host supplies one, so the `pet`
/// token also names it without a GUID.
fn is_present_pet(sim: &SimState, unit: &str, guid: Option<&str>) -> bool {
    let has_pet_guid = || guid.is_some() && guid == existing_guid_for_unit(sim, "pet").as_deref();
    sim.pet.is_present() && (unit == "pet" || has_pet_guid())
}

fn player_attack_skills(sim: &SimState) -> [SkillValue; 3] {
    [
        slot_line(sim, MAIN_HAND_SLOT, Some(UNARMED)),
        slot_line(sim, OFF_HAND_SLOT, Some(UNARMED)),
        slot_line(sim, RANGED_SLOT, None),
    ]
    .map(|line| line_value(sim, line))
}

/// Skill line of the item in `slot`; `empty` is the line of an empty slot.
/// `None`: no skill line, as for a shield.
pub(crate) fn slot_line(
    sim: &SimState,
    slot: i32,
    empty: Option<&'static str>,
) -> Option<&'static str> {
    const WEAPON_CLASS: u8 = 2;
    let Some(equipped) = sim.player.equipped_items.get(&slot) else {
        return empty;
    };
    sim.item_kind(equipped.item_id)
        .filter(|kind| kind.class == WEAPON_CLASS)
        .and_then(|kind| weapon_line_name(kind.subclass))
}

/// Skill line of a weapon subclass. INFERRED: Fist Weapons reads Unarmed, as an
/// empty hand does.
fn weapon_line_name(subclass: u8) -> Option<&'static str> {
    match subclass {
        0 => Some("Axes"),
        1 => Some("Two-Handed Axes"),
        2 => Some("Bows"),
        3 => Some("Guns"),
        4 => Some("Maces"),
        5 => Some("Two-Handed Maces"),
        6 => Some("Polearms"),
        7 => Some("Swords"),
        8 => Some("Two-Handed Swords"),
        10 => Some("Staves"),
        13 => Some(UNARMED),
        15 => Some("Daggers"),
        16 => Some("Thrown"),
        18 => Some("Crossbows"),
        19 => Some("Wands"),
        20 => Some("Fishing"),
        _ => None,
    }
}

/// INFERRED: Mists has no weapon or defense skill lines; Cataclysm removed them.
#[cfg(feature = "client-mists")]
fn line_value(_sim: &SimState, _name: Option<&str>) -> SkillValue {
    SkillValue::default()
}

/// The base includes the temporary points and is 0 at rank 0. No line: 0, 0.
#[cfg(not(feature = "client-mists"))]
fn line_value(sim: &SimState, name: Option<&str>) -> SkillValue {
    sim.wrath_legacy
        .skills
        .iter()
        .find(|skill| !skill.is_header && Some(skill.name.as_str()) == name)
        .map_or_else(SkillValue::default, |skill| {
            let base = match skill.rank {
                0 => 0,
                rank => rank + skill.temporary_points,
            };
            SkillValue {
                base,
                modifier: skill.modifier.max(-base),
            }
        })
}

fn push_skills(state: &mut LuaState, values: &[SkillValue]) -> u32 {
    for value in values {
        state.push(Val::Num(f64::from(value.base)));
        state.push(Val::Num(f64::from(value.modifier)));
    }
    values.len() as u32 * 2
}
