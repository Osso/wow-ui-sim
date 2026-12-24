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
//! - `IsBattlefieldArena()`  — `world.battlefield_arena`

use crate::c_api::c_instance_encounter::is_encounter_in_progress;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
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

fn is_pvp_timer_running(state: &mut LuaState) -> LuaResult<u32> {
    let running = borrow_state_mut(state)?.pvp_timer_running;
    state.push(Val::Bool(running));
    Ok(1)
}

fn get_pvp_timer(state: &mut LuaState) -> LuaResult<u32> {
    let remaining_ms = {
        let sim = borrow_state(state)?;
        if !sim.player.present {
            0
        } else if !sim.pvp_timer_running {
            301_000
        } else {
            let now = sim.cached_clock_ms();
            let difference = sim.pvp_timer_deadline_ms.wrapping_sub(now);
            if (difference as i32) > 0 {
                difference.wrapping_add(1_000)
            } else {
                999
            }
        }
    };
    state.push(Val::Num(remaining_ms as f64));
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
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "IsInsane", is_insane)?;
    }
    LuaApiMut::register_function(lua, "InCombatLockdown", in_combat_lockdown)?;
    LuaApiMut::register_function(lua, "IsEncounterInProgress", is_encounter_in_progress)?;
    LuaApiMut::register_function(lua, "IsResting", is_resting)?;
    LuaApiMut::register_function(lua, "IsFlyableArea", is_flyable_area)?;
    LuaApiMut::register_function(lua, "IsInInstance", is_in_instance)?;
    LuaApiMut::register_function(lua, "IsBattlefieldArena", is_battlefield_arena)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "IsActiveBattlefieldArena", is_active_battlefield_arena)?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Wrath
    ) {
        LuaApiMut::register_function(lua, "IsPVPTimerRunning", is_pvp_timer_running)?;
        if matches!(LuaApiMut::get_global_val(lua, "GetPVPTimer"), Val::Nil) {
            LuaApiMut::register_function(lua, "GetPVPTimer", get_pvp_timer)?;
        }
    }
    Ok(())
}
