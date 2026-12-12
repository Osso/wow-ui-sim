//! Legacy instance globals backed by the current simulated world.
//!
//! The difficulty mapping is shared with `C_EncounterJournal`. Mapping 233→16
//! and 250→17 is VERIFIED for Forever (R88gb) and INFERRED for Retail.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{Lua, LuaApiMut, LuaResult, Val};

const DEFAULT_DUNGEON_DIFFICULTY_ID: i32 = 1;

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    // PTR keeps its temporary Lua GetBaseDifficultyID fallback; only
    // GetDungeonDifficultyID is restored for PTR (InstanceDocumentation.lua:85).
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        LuaApiMut::register_function(
            lua,
            "GetBaseDifficultyID",
            crate::c_api::c_encounter_journal_difficulty::get_base_difficulty_id,
        )?;
    }
    LuaApiMut::register_function(lua, "GetDungeonDifficultyID", get_dungeon_difficulty_id)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        register_selection(lua)?;
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "ResetInstances", reset_instances)?;
    Ok(())
}

fn get_dungeon_difficulty_id(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (R88g9, native evidence pending): use current difficulty; default to normal when unset.
    let sim = borrow_state(state)?;
    let selected = sim.world.selected_dungeon_difficulty;
    let difficulty = match selected.unwrap_or(sim.world.instance_difficulty) {
        id if id > 0 => id,
        _ => DEFAULT_DUNGEON_DIFFICULTY_ID,
    };
    drop(sim);
    state.push(Val::Num(f64::from(difficulty)));
    Ok(1)
}

// Retail and Forever InstanceDocumentation.lua:199,209,220. INFERRED:
// a local selection outside an instance does not change the current instance.
fn register_selection(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetDungeonDifficultyID", set_dungeon_difficulty)?;
    LuaApiMut::register_function(lua, "SetRaidDifficultyID", set_raid_difficulty)?;
    LuaApiMut::register_function(lua, "SetLegacyRaidDifficultyID", set_legacy_raid_difficulty)
}

fn set_dungeon_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !sim.world.in_instance && matches!(id, 1 | 2 | 23) {
        sim.world.selected_dungeon_difficulty = Some(id);
    }
    Ok(0)
}

fn set_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever {
        return queue_forever_raid_difficulty(state, id, false);
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !sim.world.in_instance && matches!(id, 14 | 15 | 16) {
        sim.world.selected_raid_difficulty = Some(id);
    }
    Ok(0)
}

fn set_legacy_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    #[cfg(feature = "client-wowforever")]
    if ACTIVE == ClientProfile::WowForever {
        return queue_forever_raid_difficulty(state, id, true);
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if !sim.world.in_instance && matches!(id, 3..=6) {
        sim.world.selected_legacy_raid_difficulty = Some(id);
    }
    Ok(0)
}

// R88h202 difficulty: a request is not a selection update. Keep admission
// outside the instance; force does not exempt the known eligibility checks.
#[cfg(feature = "client-wowforever")]
fn queue_forever_raid_difficulty(state: &mut LuaState, id: i32, legacy: bool) -> LuaResult<u32> {
    use crate::lua_api::globals::group_queries::relationships::is_group_leader;
    use crate::lua_api::methods::borrow_state_mut;
    use crate::lua_bridge::FromStack;
    let force = Option::<bool>::from_stack(state, 2)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    let eligible = super::forever_difficulty_info::is_selectable_raid(&sim, id, legacy);
    let can_request = !sim.party_group_active || is_group_leader(&sim, "player");
    if sim.world.in_instance || !can_request || !eligible {
        return Ok(0);
    }
    let pending = if legacy {
        &mut sim.world.pending_legacy_raid_difficulty
    } else {
        &mut sim.world.pending_raid_difficulty
    };
    *pending = Some((id, force));
    Ok(0)
}

// Forever InstanceDocumentation.lua:195 and GameDialogDefs.lua:654–660.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if sim.global_observations.show_reset_instances && !sim.world.in_instance {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}
