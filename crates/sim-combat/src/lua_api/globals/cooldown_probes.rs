//! Cooldown / spell-stat probe globals.
//!
//! Migrates 6 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetSpellCooldown(spellID)`           → `(start, duration, enable, modRate)`
//!   from `SimState.spell_cooldowns[spellID]`. GCD bleeds in via the
//!   existing `spell_cooldown_times` helper so action bars show the
//!   GCD sweep.
//! - `GetActionCooldown(slot)`             → same shape, resolving
//!   `action_bars[slot]` to a spell id first.
//! - `GetInventoryItemCooldown(unit, slot)`→ `(start, duration, enable)`
//!   of the item in the equipment slot.
//! - `GetSpellBonusDamage(school)`         → `player_power::spell_power`: 0 for the physical
//!   school, else the intellect of the player.
//! - `GetSpellBonusHealing()`              → `player_power::healing_power`.
//! - `GetSpellLevelLearned(spellID)`       → 1 for known spells, else 0.

use crate::c_api::action_macros::{MacroTarget, action_target};
use crate::c_api::c_secrets::push_stat_number;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::helpers::item_cooldown_pair;
use crate::lua_api::globals::action_bar_api::spell_cooldown_times;
use crate::lua_api::methods::borrow_state;
#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wrath")))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use crate::player_power::{healing_power, spell_power};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::c_api::ammo_slot;

fn stack_u32(state: &LuaState, index: i32) -> Option<u32> {
    match stack_val(state, index) {
        Val::Num(n) if n >= 0.0 => Some(n as u32),
        _ => None,
    }
}

fn stack_i32(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn push_cooldown_quad(state: &mut LuaState, start: f64, duration: f64) {
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0)); // enable = 1 (active). 0 = disabled.
    state.push(Val::Num(1.0)); // modRate = 1x (no talent acceleration).
}

/// The spell of `(slot, bookType)` or `(spellID)`. The spellbooks of Mists
/// (`Mists/SpellBookFrame.lua:560`) and Era (`Classic/SpellBookFrame.lua:324`) give a book slot.
#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wrath")))]
fn cooldown_spell_argument(state: &LuaState) -> LuaResult<Option<u32>> {
    use super::combat_verbs::{is_spellbook_book_type, spell_id_for_spellbook_slot};
    use super::real::pet_spell_book;

    if pet_spell_book::is_pet_book(state, 2) {
        return Ok(pet_spell_book::slot_spell(state, 1)?.map(|spell| spell.spell_id));
    }
    let number = stack_u32(state, 1);
    let book = Option::<String>::from_stack(state, 2)?;
    if book.is_some_and(|book| is_spellbook_book_type(&book)) {
        return Ok(number.and_then(|slot| spell_id_for_spellbook_slot(state, slot)));
    }
    Ok(number)
}

/// `GetSpellCooldown(spellID)` or `(slot, bookType)`: `(start, duration, enable, modRate)`.
/// Wrath has its own function (`real/wrath_globals/spellbook.rs`).
#[cfg(not(any(feature = "retail-12-0-0", feature = "client-wrath")))]
fn get_spell_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = match crate::lua_api::globals::combat_verbs::known_rank_argument(state, 1) {
        Some(id) => id,
        None => cooldown_spell_argument(state)?.unwrap_or(0),
    };
    let (start, duration) = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        spell_cooldown_times(&sim, spell_id, now)
    };
    push_cooldown_quad(state, start, duration);
    Ok(4)
}

/// `GetActionCooldown(slot)` — retail: `(start, duration, enable, modRate)`.
/// The cooldown of the spell or of the item in the slot or its macro, with the global cooldown.
fn get_action_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_u32(state, 1).unwrap_or(0);
    let target = action_target(state, slot)?;
    let (start, duration) = {
        let sim = borrow_state(state)?;
        match target {
            Some(MacroTarget::Spell(spell_id)) => {
                let now = sim.clock_elapsed().as_secs_f64();
                spell_cooldown_times(&sim, spell_id, now)
            }
            Some(MacroTarget::Item(item_id)) => item_cooldown_pair(&sim, Some(item_id)),
            _ => (0.0, 0.0),
        }
    };
    push_cooldown_quad(state, start, duration);
    Ok(4)
}

/// `GetInventoryItemCooldown(unit, slot)` — retail: `(start, duration, enable)`.
/// The sim only models cooldowns for the player's equipment.
fn get_inventory_item_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 2).unwrap_or(0);
    let sim = borrow_state(state)?;
    if ammo_slot::is_ammo_slot(slot) {
        let enabled = ammo_slot::is_enabled(&sim);
        drop(sim);
        return Ok(if enabled {
            push_ammo_cooldown(state)
        } else {
            0
        });
    }
    let (start, duration) = item_cooldown_pair(&sim, ItemSlot::Equipment(slot).item_id(&sim));
    drop(sim);
    state.push(Val::Num(start));
    state.push(Val::Num(duration));
    state.push(Val::Num(1.0));
    Ok(3)
}

/// VERIFIED (answer 703): the same values with and without ammo.
fn push_ammo_cooldown(state: &mut LuaState) -> u32 {
    for _ in 0..3 {
        state.push(Val::Num(0.0));
    }
    state.push(Val::Bool(false));
    4
}

/// `GetSpellBonusDamage(school)`: the spell power for the school, see `player_power`. An argument that
/// is not a number has the value of the magic schools (rule of the simulator).
fn get_spell_bonus_damage(state: &mut LuaState) -> LuaResult<u32> {
    let argument = stack_val(state, 1);
    // AllowedWhenUntainted: the check of the caller is before the state and the output.
    #[cfg(feature = "retail-12-0-5")]
    let argument = rilua::table_security::unwrap_secret(state, argument).map_err(|error| {
        rilua::runtime_error(format!("GetSpellBonusDamage: argument 1: {error}"))
    })?;
    let school = match argument {
        Val::Num(school) => school as u32,
        _ => 0,
    };
    let power = spell_power(&borrow_state(state)?.player, school);
    push_stat_number(state, power)?;
    Ok(1)
}

/// `GetSpellBonusHealing()`: the healing spell power.
fn get_spell_bonus_healing(state: &mut LuaState) -> LuaResult<u32> {
    let power = healing_power(&borrow_state(state)?.player);
    push_stat_number(state, power)?;
    Ok(1)
}

/// `GetSpellLevelLearned(spellID)` — retail returns the level at which
/// the player learned the spell. The shared legacy/`C_Spell` model reports 1
/// for any known spell, 0 for unknown ones.
fn get_spell_level_learned(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = stack_u32(state, 1).unwrap_or(0);
    let level = borrow_state(state)
        .map(|sim| crate::c_api::c_spell::spell_level_learned(&sim, spell_id))
        .unwrap_or(0.0);
    state.push(Val::Num(level));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(any(feature = "retail-12-0-0", feature = "client-wrath")))]
    LuaApiMut::register_function(lua, "GetSpellCooldown", get_spell_cooldown)?;
    LuaApiMut::register_function(lua, "GetActionCooldown", get_action_cooldown)?;
    LuaApiMut::register_function(lua, "GetInventoryItemCooldown", get_inventory_item_cooldown)?;
    LuaApiMut::register_function(lua, "GetSpellBonusDamage", get_spell_bonus_damage)?;
    LuaApiMut::register_function(lua, "GetSpellBonusHealing", get_spell_bonus_healing)?;
    LuaApiMut::register_function(lua, "GetSpellLevelLearned", get_spell_level_learned)?;
    Ok(())
}
