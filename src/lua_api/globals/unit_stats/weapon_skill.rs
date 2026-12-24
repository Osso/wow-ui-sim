//! `UnitAttackBothHands(unit)`: the weapon skill of each hand.
//!
//! VERIFIED: four numbers `(mainBase, mainModifier, offBase, offModifier)`, from
//! the API lists of Era, Anniversary and Mists and from `PaperDollFrame.lua` of Wrath.
//!
//! INFERRED: the skill line of the equipped weapon gives the values of the player.
//! A hand without a weapon (empty, shield or held item) has the Unarmed skill.
//! A unit or a weapon without a skill line has 5 points per level and no modifier,
//! as `UnitDefense` and `UnitRangedAttack` have. A unit that does not exist has zeros.

use super::{lookup_unit_stats, unit_token};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const MAIN_HAND_SLOT: i32 = 16;
const OFF_HAND_SLOT: i32 = 17;

#[derive(Clone, Copy)]
struct WeaponSkill {
    base: i32,
    modifier: i32,
}

pub(super) fn unit_attack_both_hands(state: &mut LuaState) -> LuaResult<u32> {
    let unit = unit_token(state);
    let hands = {
        let sim = borrow_state(state)?;
        [MAIN_HAND_SLOT, OFF_HAND_SLOT].map(|slot| weapon_skill(&sim, &unit, slot))
    };
    for skill in hands {
        state.push(Val::Num(f64::from(skill.base)));
        state.push(Val::Num(f64::from(skill.modifier)));
    }
    Ok(4)
}

fn weapon_skill(sim: &SimState, unit: &str, slot: i32) -> WeaponSkill {
    let learned = (unit == "player")
        .then(|| learned_skill(sim, slot))
        .flatten();
    learned.unwrap_or_else(|| WeaponSkill {
        base: (lookup_unit_stats(sim, unit).level * 5).max(0),
        modifier: 0,
    })
}

/// INFERRED: Mists has no weapon skill lines; Cataclysm removed them.
#[cfg(feature = "client-mists")]
fn learned_skill(_sim: &SimState, _slot: i32) -> Option<WeaponSkill> {
    None
}

/// The rank includes the temporary points, as `SkillFrame.lua` shows it.
#[cfg(not(feature = "client-mists"))]
fn learned_skill(sim: &SimState, slot: i32) -> Option<WeaponSkill> {
    let name = skill_line_name(sim, slot)?;
    sim.wrath_legacy
        .skills
        .iter()
        .find(|skill| !skill.is_header && skill.name == name)
        .map(|skill| WeaponSkill {
            base: skill.rank + skill.temporary_points,
            modifier: skill.modifier,
        })
}

/// Skill line of the item in the hand. `None`: a weapon type without a skill line.
#[cfg(not(feature = "client-mists"))]
fn skill_line_name(sim: &SimState, slot: i32) -> Option<&'static str> {
    const WEAPON_CLASS: u8 = 2;
    let weapon = sim
        .player
        .equipped_items
        .get(&slot)
        .and_then(|equipped| sim.item_kind(equipped.item_id))
        .filter(|kind| kind.class == WEAPON_CLASS);
    match weapon {
        Some(weapon) => weapon_line_name(weapon.subclass),
        None => Some("Unarmed"),
    }
}

/// Skill line of a weapon subclass. `None`: a weapon type without a skill line.
#[cfg(not(feature = "client-mists"))]
pub(crate) fn weapon_line_name(subclass: u8) -> Option<&'static str> {
    match subclass {
        0 => Some("Axes"),
        1 => Some("Two-Handed Axes"),
        4 => Some("Maces"),
        5 => Some("Two-Handed Maces"),
        6 => Some("Polearms"),
        7 => Some("Swords"),
        8 => Some("Two-Handed Swords"),
        10 => Some("Staves"),
        13 => Some("Fist Weapons"),
        15 => Some("Daggers"),
        _ => None,
    }
}
