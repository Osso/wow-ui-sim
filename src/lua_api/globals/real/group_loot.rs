//! Loot questions of a group on the clients with the classic loot window: an item that binds asks
//! the player, and the master looter gives an item to a candidate.

use crate::c_api::c_loot::{claim_slot, give_slot_away};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, create_string, create_string_static};
use crate::lua_api::state::LootSlot;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const BIND_ON_PICKUP: u8 = 1;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsMasterLooter", is_master_looter)?;
    // Wrath has its own form of these: `wrath_globals/world_trade/{loot,master_loot}.rs`.
    if ACTIVE != ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "ConfirmLootSlot", confirm_loot_slot)?;
        LuaApiMut::register_function(lua, "GetMasterLootCandidate", get_master_loot_candidate)?;
        LuaApiMut::register_function(lua, "GiveMasterLoot", give_master_loot)?;
    }
    Ok(())
}

fn player_is_master_looter(sim: &SimState) -> bool {
    sim.party_group_active
        && sim.loot_method.method == "master"
        && sim.loot_method.party_master_index == 0
}

/// The player distributes this slot as the master looter.
pub(crate) fn is_master_loot(sim: &SimState, index: usize) -> bool {
    let Some(LootSlot::Item(item)) = sim.loot_slot_at(index) else {
        return false;
    };
    let quality = sim
        .item_info(item.item_id)
        .map(|item| i32::from(item.quality));
    ACTIVE.is_classic()
        && player_is_master_looter(sim)
        && quality.is_some_and(|quality| quality >= sim.loot_method.threshold)
}

/// INFERRED: only a player in a group gets the question.
fn binds_in_group(sim: &SimState, index: usize) -> bool {
    let Some(LootSlot::Item(item)) = sim.loot_slot_at(index) else {
        return false;
    };
    let bonding = sim.item_info(item.item_id).map(|item| item.bonding);
    ACTIVE.is_classic() && sim.party_group_active && bonding == Some(BIND_ON_PICKUP)
}

/// Take a slot, or ask first.
pub(crate) fn request_slot(state: &mut LuaState, index: usize) -> LuaResult<()> {
    let (master, binds) = {
        let sim = borrow_state(state)?;
        (is_master_loot(&sim, index), binds_in_group(&sim, index))
    };
    if master {
        return dispatch_event_now(state, "OPEN_MASTER_LOOT_LIST", &[]);
    }
    if binds {
        let slot = Val::Num((index + 1) as f64);
        return dispatch_event_now(state, "LOOT_BIND_CONFIRM", &[slot]);
    }
    claim_slot(state, index)
}

fn slot_argument(state: &LuaState) -> LuaResult<Option<usize>> {
    let slot = i32::from_stack(state, 1)?;
    Ok(usize::try_from(slot)
        .ok()
        .and_then(|slot| slot.checked_sub(1)))
}

fn confirm_loot_slot(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(index) = slot_argument(state)? {
        claim_slot(state, index)?;
    }
    Ok(0)
}

fn is_master_looter(state: &mut LuaState) -> LuaResult<u32> {
    let master = player_is_master_looter(&*borrow_state(state)?);
    state.push(Val::Bool(master));
    Ok(1)
}

/// Name and class index of a candidate: the player is 1 and the members follow. INFERRED: a member
/// without a connection is no candidate.
fn candidate(sim: &SimState, index: i32) -> Option<(String, i32)> {
    if index == 1 {
        return Some((sim.player.name.clone(), sim.player.class_index));
    }
    let member = usize::try_from(index).ok()?.checked_sub(2)?;
    let member = sim.party_members.get(member)?;
    member
        .connected
        .then(|| (member.name.clone(), member.class_index))
}

/// Slot and candidate of the arguments, if the player distributes the slot.
fn distribution(state: &LuaState) -> LuaResult<Option<(usize, i32, (String, i32))>> {
    let slot = slot_argument(state)?;
    let index = i32::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    let slot = slot.filter(|slot| is_master_loot(&sim, *slot));
    Ok(slot
        .zip(candidate(&sim, index))
        .map(|(slot, person)| (slot, index, person)))
}

fn get_master_loot_candidate(state: &mut LuaState) -> LuaResult<u32> {
    let Some((_, _, (name, class))) = distribution(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let (class_name, class_file, _) = class_info_by_index(class);
    let name = create_string(state, &name);
    let class_name = create_string_static(state, class_name);
    let class_file = create_string_static(state, class_file);
    for value in [name, class_name, class_file] {
        state.push(value);
    }
    Ok(3)
}

fn give_master_loot(state: &mut LuaState) -> LuaResult<u32> {
    match distribution(state)? {
        Some((slot, 1, _)) => claim_slot(state, slot)?,
        Some((slot, _, _)) => give_slot_away(state, slot)?,
        None => {}
    }
    Ok(0)
}
