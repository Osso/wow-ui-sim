//! State-backed loot-method probe + refresh globals.
//!
//! Migrates 3 entries off `GLOBAL_ZERO_STUBS`:
//!
//! - `GetLootMethod()`             → `(method, partyMasterIndex,
//!   raidMasterIndex)` from `SimState.loot_method`.
//! - `GetMasterLooterThreshold()`  → `loot_method.threshold` (item
//!   quality enum, 0..=4).
//! - `RequestPartyLootMethod()`    → fires `PARTY_LOOT_METHOD_CHANGED`
//!   so listeners re-poll on demand.

use crate::event::Event;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// `GetLootMethod()` — retail returns `(method, partyMasterIndex,
/// raidMasterIndex)`. Master-looter indices stay 0 when `method` is
/// anything other than `"master"`.
fn get_loot_method(state: &mut LuaState) -> LuaResult<u32> {
    let (method, party_idx, raid_idx) = {
        let sim = borrow_state(state)?;
        (
            sim.loot_method.method.clone(),
            sim.loot_method.party_master_index,
            sim.loot_method.raid_master_index,
        )
    };
    let method_val = create_string(state, &method);
    state.push(method_val);
    state.push(Val::Num(party_idx as f64));
    state.push(Val::Num(raid_idx as f64));
    Ok(3)
}

/// `GetMasterLooterThreshold()` — retail returns the item quality
/// cutoff (enum value 0..=4).
fn get_master_looter_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let threshold = borrow_state(state)?.loot_method.threshold;
    state.push(Val::Num(threshold as f64));
    Ok(1)
}

/// Loot opt-out selection; unsupplied state is false (not opted out).
fn get_opt_out_of_loot(state: &mut LuaState) -> LuaResult<u32> {
    let opt_out = borrow_state(state)?.loot_method.opt_out;
    state.push(Val::Bool(opt_out));
    Ok(1)
}

/// `RequestPartyLootMethod()` — retail asks the server to re-send the
/// party's current loot method, which fires `PARTY_LOOT_METHOD_CHANGED`.
/// The sim already holds authoritative state, so we just replay the
/// event for listeners.
fn request_party_loot_method(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.events.push(Event {
        name: "PARTY_LOOT_METHOD_CHANGED".to_string(),
        args: Vec::new(),
    });
    Ok(0)
}

/// `SetOptOutOfLoot(optOut)` — the Retail unit popup passes `1` or `nil`.
/// INFERRED (R-ag10-16): no event fires; the popup re-reads `GetOptOutOfLoot`.
fn set_opt_out_of_loot(state: &mut LuaState) -> LuaResult<u32> {
    let opt_out = !matches!(
        crate::lua_bridge::stack_val(state, 1),
        Val::Nil | Val::Bool(false)
    );
    borrow_state_mut(state)?.loot_method.opt_out = opt_out;
    Ok(0)
}

/// `SetLootThreshold(quality)` — the group leader sets the group-loot item
/// quality threshold (the Retail popup offers 2 Uncommon .. 4 Epic).
/// INFERRED (R-ag10-16): ungrouped players, non-leaders and other qualities
/// change nothing; a change fires `PARTY_LOOT_METHOD_CHANGED`.
fn set_loot_threshold(state: &mut LuaState) -> LuaResult<u32> {
    let quality = match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(n) if matches!(n, 2.0 | 3.0 | 4.0) => n as i32,
        _ => return Ok(0),
    };
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let grouped = sim.party_group_active && !sim.party_members.is_empty();
        let leader = grouped && sim.party_leader_index.is_none();
        let changed = leader && sim.loot_method.threshold != quality;
        if changed {
            sim.loot_method.threshold = quality;
        }
        changed
    };
    if changed {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "PARTY_LOOT_METHOD_CHANGED",
            &[],
        )?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLootMethod", get_loot_method)?;
    LuaApiMut::register_function(lua, "GetMasterLooterThreshold", get_master_looter_threshold)?;
    register_loot_selection_globals(lua)?;
    LuaApiMut::register_function(lua, "RequestPartyLootMethod", request_party_loot_method)?;
    Ok(())
}

fn register_loot_selection_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::Retail {
        LuaApiMut::register_function(lua, "GetMasterLootCandidate", get_master_loot_candidate)?;
        LuaApiMut::register_function(lua, "GiveMasterLoot", give_master_loot)?;
    }
    if matches!(
        ACTIVE,
        ClientProfile::Wrath | ClientProfile::Retail | ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "GetLootThreshold", get_master_looter_threshold)?;
        LuaApiMut::register_function(lua, "GetOptOutOfLoot", get_opt_out_of_loot)?;
    }
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        LuaApiMut::register_function(lua, "SetOptOutOfLoot", set_opt_out_of_loot)?;
        LuaApiMut::register_function(lua, "SetLootThreshold", set_loot_threshold)?;
    }
    Ok(())
}

/// Master-loot candidate row (1-based slot + roster index) or None when
/// master mode/slot/roster do not supply one. Index 1 is the player;
/// later indices follow `party_members` order.
fn master_loot_candidate(
    sim: &crate::lua_api::SimState,
    slot: i32,
    index: i32,
) -> Option<(String, &'static str, &'static str)> {
    if sim.loot_method.method != "master" || slot < 1 || index < 1 {
        return None;
    }
    if sim.loot_slot_at((slot - 1) as usize).is_none() {
        return None;
    }
    let (name, class_index) = if index == 1 {
        (sim.player.name.clone(), sim.player.class_index)
    } else {
        let member = sim.party_members.get((index - 2) as usize)?;
        (member.name.clone(), member.class_index)
    };
    let (label, file, _) = crate::lua_api::game_data::class_info_by_index(class_index);
    Some((name, file, label))
}

/// `GetMasterLootCandidate(slot, index)` -> (name, classFile, className) or nil.
/// INFERRED return shape from the MasterLooterFrame_UpdatePlayers consumer.
fn get_master_loot_candidate(state: &mut LuaState) -> LuaResult<u32> {
    let slot: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let index: i32 = crate::lua_bridge::FromStack::from_stack(state, 2)?;
    let row = {
        let sim = borrow_state(state)?;
        master_loot_candidate(&sim, slot, index)
    };
    match row {
        Some((name, file, label)) => {
            let name_val = create_string(state, &name);
            state.push(name_val);
            let file_val = create_string(state, file);
            state.push(file_val);
            let label_val = create_string(state, label);
            state.push(label_val);
            Ok(3)
        }
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

/// `GiveMasterLoot(slot, index)` — assign the slotted item to the roster
/// candidate and clear the loot slot via the shared claim path.
/// INFERRED: native assignment events pending decomp answer.
fn give_master_loot(state: &mut LuaState) -> LuaResult<u32> {
    let slot: i32 = crate::lua_bridge::FromStack::from_stack(state, 1)?;
    let index: i32 = crate::lua_bridge::FromStack::from_stack(state, 2)?;
    let valid = {
        let sim = borrow_state(state)?;
        master_loot_candidate(&sim, slot, index).is_some()
    };
    if !valid {
        return Ok(0);
    }
    crate::c_api::c_loot::claim_slot(state, (slot - 1) as usize)?;
    Ok(0)
}
