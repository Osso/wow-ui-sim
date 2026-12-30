//! Combat / lockdown probe globals backed by `SimState`.
//!
//! Migrates 6 entries off `GLOBAL_FALSE_STUBS` onto real Rust impls:
//!
//! - `InCombatLockdown()`    — combat bit, except Wrath's reload permission window
//! - `IsEncounterInProgress()` — `world.encounter_in_progress`
//! - `IsResting()`           — `player.is_resting`
//! - `IsFlyableArea()`       — `world.flyable_area`
//! - `IsInInstance()`        — world instance flag plus active Delve on 12.0.5;
//!                              returns the live host instance type.
//! - `IsBattlefieldArena()`  — (classic clients only) `world.battlefield_arena`

use crate::c_api::c_instance_encounter::is_encounter_in_progress;
use crate::c_api::c_pvp::pvp_flag;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
#[cfg(not(modern_retail_api))]
use crate::lua_api::state::BattlefieldStatus;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn in_combat_lockdown(state: &mut LuaState) -> LuaResult<u32> {
    let in_combat = borrow_state_mut(state)?.in_combat_lockdown();
    state.push(Val::Bool(in_combat));
    Ok(1)
}

fn is_resting(state: &mut LuaState) -> LuaResult<u32> {
    let resting = borrow_state_mut(state)?.player.is_resting;
    state.push(Val::Bool(resting));
    Ok(1)
}

fn is_flyable_area(state: &mut LuaState) -> LuaResult<u32> {
    let flyable = borrow_state_mut(state)?.world.flyable_area;
    state.push(Val::Bool(flyable));
    Ok(1)
}

/// `IsInInstance()` — returns `(isInInstance, instanceType)` from host state.
/// 12.0.5 active Delves are instances; the host supplies the type separately.
fn is_in_instance(state: &mut LuaState) -> LuaResult<u32> {
    let (in_instance, kind) = {
        let st = borrow_state_mut(state)?;
        let active_delve = cfg!(feature = "retail-12-0-5") && st.has_active_delve;
        // INFERRED composition: Delve exit does not clear an independent instance.
        (
            st.world.in_instance || active_delve,
            st.world.instance_type.clone(),
        )
    };
    state.push(Val::Bool(in_instance));
    let kind_val = create_string(state, &kind);
    state.push(kind_val);
    Ok(2)
}

fn is_battlefield_arena(state: &mut LuaState) -> LuaResult<u32> {
    let arena = borrow_state_mut(state)?.world.battlefield_arena;
    state.push(Val::Bool(arena));
    Ok(1)
}

/// `IsActiveBattlefieldArena()`: in an arena, and whether its match is registered (rated).
fn is_active_battlefield_arena(state: &mut LuaState) -> LuaResult<u32> {
    let (arena_active, has_arena_record) = {
        let sim = borrow_state(state)?;
        (
            sim.world.battlefield_arena && sim.player.present,
            sim.world.current_arena_record_flag,
        )
    };
    state.push(Val::Bool(arena_active));
    state.push(Val::Bool(has_arena_record));
    Ok(2)
}

/// `InActiveBattlefield()`: the player is inside a battleground or an arena. The stock score window
/// takes new scores only then.
#[cfg(not(modern_retail_api))]
fn in_active_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let active = {
        let sim = borrow_state(state)?;
        sim.is_active_battlefield || sim.battlefield_queue.status == BattlefieldStatus::Active
    };
    state.push(Val::Bool(active));
    Ok(1)
}

fn is_pvp_timer_running(state: &mut LuaState) -> LuaResult<u32> {
    let running = pvp_flag::is_timer_running(&*borrow_state(state)?);
    state.push(Val::Bool(running));
    Ok(1)
}

fn get_pvp_timer(state: &mut LuaState) -> LuaResult<u32> {
    let value = pvp_flag::timer_value_ms(&*borrow_state(state)?);
    state.push(Val::Num(value.into()));
    Ok(1)
}

// VERIFIED (R88h223, PlayerScriptDocumentation.lua:1144): one Boolean.
fn is_insane(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (R88h223): search the player's auras for spell 194249.
    const INSANE_AURA_ID: i32 = 194249;
    let active = borrow_state(state)?
        .player
        .buffs
        .iter()
        .any(|aura| aura.spell_id == INSANE_AURA_ID);
    state.push(Val::Bool(active));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "IsInsane", is_insane)?;
    }
    LuaApiMut::register_function(lua, "InCombatLockdown", in_combat_lockdown)?;
    LuaApiMut::register_function(lua, "IsEncounterInProgress", is_encounter_in_progress)?;
    LuaApiMut::register_function(lua, "IsResting", is_resting)?;
    LuaApiMut::register_function(lua, "IsFlyableArea", is_flyable_area)?;
    LuaApiMut::register_function(lua, "IsInInstance", is_in_instance)?;
    if crate::client_profile::ACTIVE.is_classic() {
        LuaApiMut::register_function(lua, "IsBattlefieldArena", is_battlefield_arena)?;
    }
    LuaApiMut::register_function(lua, "IsActiveBattlefieldArena", is_active_battlefield_arena)?;
    #[cfg(not(modern_retail_api))]
    LuaApiMut::register_function(lua, "InActiveBattlefield", in_active_battlefield)?;
    LuaApiMut::register_function(lua, "IsPVPTimerRunning", is_pvp_timer_running)?;
    LuaApiMut::register_function(lua, "GetPVPTimer", get_pvp_timer)?;
    Ok(())
}
