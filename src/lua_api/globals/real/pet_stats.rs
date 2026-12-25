//! Legacy hunter / warlock pet-stat probe globals backed by `SimState`.
//!
//! Migrates 4 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetPetExperience()`    → `(pet.xp, pet.xp_max)`
//! - `GetPetHappiness()`     → `(pet.happiness, pet.damage_percent,
//!   pet.loyalty_rate)`; `nil, 100, 0` without happiness on Mists, Era and Anniversary
//! - `GetPetLoyalty()`       → `pet.loyalty_label` (string, or nil
//!   when empty)
//! - `GetPetTimeInCombat()`  → `pet.time_in_combat`
//! - `GetPetSpellBonusDamage()` → explicit `pet.spell_bonus_damage`, 0 when unset.
//!
//! Patch 4.1.0 removed happiness from retail. Its registration and handler
//! remain available to non-retail profiles; existing pet state is preserved.
//! Loyalty is outside that page's removal list and unchanged.

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::methods::{borrow_state, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn get_pet_experience(state: &mut LuaState) -> LuaResult<u32> {
    let pet = borrow_state(state)?.pet.clone();
    state.push(Val::Num(pet.xp as f64));
    state.push(Val::Num(pet.xp_max as f64));
    Ok(2)
}

#[cfg(not(feature = "retail-12-1-5"))]
/// Always three values. VERIFIED on Mists (clean-room answer 161): `nil, 100, 0` without a hunter
/// pet. INFERRED: the same on Era and Anniversary. INFERRED: also for a hunter pet on Mists, because
/// `Classic/PetFrame.lua:171` expects nil when the client has no happiness ("e.g., Cata+").
fn get_pet_happiness(state: &mut LuaState) -> LuaResult<u32> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let (pet, is_hunter_pet) = {
        let sim = borrow_state(state)?;
        (sim.pet.clone(), sim.has_hunter_pet())
    };
    let has_happiness = match ACTIVE {
        ClientProfile::Mists => false,
        ClientProfile::Era | ClientProfile::Anniversary => is_hunter_pet && pet.happiness > 0,
        _ => true,
    };
    if !has_happiness {
        state.push(Val::Nil);
        state.push(Val::Num(100.0));
        state.push(Val::Num(0.0));
        return Ok(3);
    }
    state.push(Val::Num(pet.happiness as f64));
    state.push(Val::Num(pet.damage_percent as f64));
    state.push(Val::Num(pet.loyalty_rate as f64));
    Ok(3)
}

fn get_pet_loyalty(state: &mut LuaState) -> LuaResult<u32> {
    let label = borrow_state(state)?.pet.loyalty_label.clone();
    if label.is_empty() {
        state.push(Val::Nil);
    } else {
        let val = create_string(state, &label);
        state.push(val);
    }
    Ok(1)
}

fn get_pet_time_in_combat(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = borrow_state(state)?.pet.time_in_combat as f64;
    state.push(Val::Num(seconds));
    Ok(1)
}

fn get_pet_spell_bonus_damage(state: &mut LuaState) -> LuaResult<u32> {
    let bonus = borrow_state(state)?.pet.spell_bonus_damage.unwrap_or(0.0);
    push_stat_number(state, bonus)?;
    Ok(1)
}

#[cfg(feature = "explicit-stat-inputs")]
fn get_pet_melee_haste(state: &mut LuaState) -> LuaResult<u32> {
    let haste = borrow_state(state)?.pet.melee_haste_pct.unwrap_or(0.0);
    push_stat_number(state, haste)?;
    Ok(1)
}

#[cfg(modern_retail_api)]
#[derive(Debug, Default, Clone, Copy)]
pub struct PetCombatStats {
    melee_crit: f64,
    spell_crit: f64,
    dodge: f64,
    melee_hit: f64,
    spell_hit: f64,
}

#[cfg(modern_retail_api)]
fn get_pet_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    let stats = borrow_state(state)?.pet.combat_stats;
    push_stat_number(state, stats.melee_crit)?;
    push_stat_number(state, stats.spell_crit)?;
    Ok(2)
}

#[cfg(modern_retail_api)]
fn get_pet_dodge_chance(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.pet.combat_stats.dodge;
    push_stat_number(state, value)?;
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_pet_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.pet.combat_stats.melee_hit;
    push_stat_number(state, value)?;
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_pet_spell_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.pet.combat_stats.spell_hit;
    push_stat_number(state, value)?;
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn set_pet_combat_stats(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let stats = PetCombatStats {
        melee_crit: f64::from_stack(state, 1)?,
        spell_crit: f64::from_stack(state, 2)?,
        dodge: f64::from_stack(state, 3)?,
        melee_hit: f64::from_stack(state, 4)?,
        spell_hit: f64::from_stack(state, 5)?,
    };
    if ![
        stats.melee_crit,
        stats.spell_crit,
        stats.dodge,
        stats.melee_hit,
        stats.spell_hit,
    ]
    .into_iter()
    .all(f64::is_finite)
    {
        return Err(rilua::runtime_error(
            "SetPetCombatStats: expected finite percentages",
        ));
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .pet
        .combat_stats = stats;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn register_forever_combat_stats(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Forever 70707 PlayerScriptDocumentation.lua:766,777,787,817.
    LuaApiMut::register_function(lua, "GetPetCritChance", get_pet_crit_chance)?;
    LuaApiMut::register_function(lua, "GetPetDodgeChance", get_pet_dodge_chance)?;
    LuaApiMut::register_function(lua, "GetPetHitChanceModifier", get_pet_hit_modifier)?;
    LuaApiMut::register_function(
        lua,
        "GetPetSpellHitChanceModifier",
        get_pet_spell_hit_modifier,
    )?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        register_forever_combat_stats(lua)?;
    }
    #[cfg(feature = "explicit-stat-inputs")]
    LuaApiMut::register_function(lua, "GetPetMeleeHaste", get_pet_melee_haste)?;
    LuaApiMut::register_function(lua, "GetPetExperience", get_pet_experience)?;
    #[cfg(not(feature = "retail-12-1-5"))]
    LuaApiMut::register_function(lua, "GetPetHappiness", get_pet_happiness)?;
    LuaApiMut::register_function(lua, "GetPetLoyalty", get_pet_loyalty)?;
    LuaApiMut::register_function(lua, "GetPetTimeInCombat", get_pet_time_in_combat)?;
    LuaApiMut::register_function(lua, "GetPetSpellBonusDamage", get_pet_spell_bonus_damage)?;
    Ok(())
}
