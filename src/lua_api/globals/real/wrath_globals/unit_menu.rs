//! Actions of the Wrath unit right-click menus whose arguments or returns differ from the
//! shared surface.

use super::{flag, flag_argument};
use crate::lua_api::globals::channel_verbs::publish_chat_list_message;
use crate::lua_api::globals::group_queries::relationships::is_group_assistant;
use crate::lua_api::globals::real::loot_method::select_loot_method;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::globals::unit_api::{
    active_group_member_index, canonical_raid_player, is_raid_group,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, table_get,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Wrath raid difficulty 1..4 is legacy difficulty ID 3..6.
const RAID_ID_OFFSET: i32 = 2;
/// The flag stays for this time after the player turns PvP off.
const PVP_UNFLAG_MS: u32 = 300_000;

pub(super) fn get_dungeon_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let world = &borrow_state(state)?.world;
        match world.in_instance {
            true => world.instance_difficulty,
            false => world.selected_dungeon_difficulty.unwrap_or(1),
        }
    };
    state.push(Val::Num(if id == 2 { 2.0 } else { 1.0 }));
    Ok(1)
}

pub(super) fn get_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let id = {
        let world = &borrow_state(state)?.world;
        match world.in_instance {
            true => Some(world.instance_difficulty),
            false => world.selected_legacy_raid_difficulty,
        }
    };
    let index = id
        .map(|id| id - RAID_ID_OFFSET)
        .filter(|index| (1..=4).contains(index))
        .unwrap_or(1);
    state.push(Val::Num(f64::from(index)));
    Ok(1)
}

/// True for a player without a group and for the group leader.
fn leads_or_alone(sim: &SimState) -> bool {
    !sim.party_group_active || sim.party_members.is_empty() || sim.party_leader_index.is_none()
}

/// The difficulty and the instance reset change only outside an instance.
fn may_change_instances(sim: &SimState) -> bool {
    !sim.world.in_instance && leads_or_alone(sim)
}

pub(super) fn set_dungeon_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = may_change_instances(&sim)
            && (1..=2).contains(&id)
            && sim.world.selected_dungeon_difficulty.unwrap_or(1) != id;
        if changed {
            sim.world.selected_dungeon_difficulty = Some(id);
        }
        changed
    };
    publish_difficulty_change(state, changed)
}

pub(super) fn set_raid_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let id = index + RAID_ID_OFFSET;
        let changed = may_change_instances(&sim)
            && (1..=4).contains(&index)
            && sim.world.selected_legacy_raid_difficulty != Some(id);
        if changed {
            sim.world.selected_legacy_raid_difficulty = Some(id);
        }
        changed
    };
    publish_difficulty_change(state, changed)
}

fn publish_difficulty_change(state: &mut LuaState, changed: bool) -> LuaResult<u32> {
    if changed {
        dispatch_event_now(state, "PLAYER_DIFFICULTY_CHANGED", &[])?;
    }
    Ok(0)
}

pub(super) fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if may_change_instances(&sim) {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}

/// INFERRED: the invited player does not answer; the chat line is the visible result.
pub(super) fn invite_unit(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    if name.is_empty() {
        return Ok(0);
    }
    let globals = Val::Table(state.global);
    let format = table_get(state, globals, "format");
    let template = table_get(state, globals, "ERR_INVITE_PLAYER_S");
    let name = create_string(state, &name);
    let message = call_function_state(state, format, &[template, name])?;
    publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")?;
    Ok(0)
}

/// Only a friendly player other than the local player can get a duel request.
pub(super) fn start_duel(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let unit = if unit.is_empty() { "target" } else { &unit };
    let requested = {
        let sim = borrow_state(state)?;
        resolve_unit_snapshot(&sim, unit).is_some_and(|other| {
            other.is_player && !other.is_enemy && other.name != sim.player.name
        })
    };
    if requested {
        let globals = Val::Table(state.global);
        let message = table_get(state, globals, "ERR_DUEL_REQUESTED");
        publish_chat_list_message(state, "CHAT_MSG_SYSTEM", message, 0, "")?;
    }
    Ok(0)
}

/// Roster name for a unit token or a member name.
fn member_name(sim: &SimState, who: &str) -> Option<String> {
    if !sim.party_group_active {
        return None;
    }
    if canonical_raid_player(sim, who) == "player" || who == sim.player.name {
        return Some(sim.player.name.clone());
    }
    if let Some(index) = active_group_member_index(sim, who) {
        return Some(sim.party_members[index].name.clone());
    }
    sim.party_members
        .iter()
        .find(|member| member.name == who)
        .map(|member| member.name.clone())
}

fn set_assistant(state: &mut LuaState, assistant: bool) -> LuaResult<u32> {
    let who = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let name = member_name(&sim, &who).filter(|_| sim.party_leader_index.is_none());
        match name {
            Some(name) if assistant => sim.party_assistants.insert(name),
            Some(name) => sim.party_assistants.remove(&name),
            None => false,
        }
    };
    if changed {
        dispatch_event_now(state, "GROUP_ROSTER_UPDATE", &[])?;
    }
    Ok(0)
}

pub(super) fn promote_to_assistant(state: &mut LuaState) -> LuaResult<u32> {
    set_assistant(state, true)
}

pub(super) fn demote_assistant(state: &mut LuaState) -> LuaResult<u32> {
    set_assistant(state, false)
}

/// The raid leader and the raid assistants are officers.
pub(super) fn is_raid_officer(state: &mut LuaState) -> LuaResult<u32> {
    let officer = {
        let sim = borrow_state(state)?;
        is_raid_group(&sim)
            && (sim.party_leader_index.is_none() || is_group_assistant(&sim, "player"))
    };
    state.push(flag(officer));
    Ok(1)
}

/// `SetLootMethod(method [, masterName])`; only the group leader changes it.
pub(super) fn set_loot_method(state: &mut LuaState) -> LuaResult<u32> {
    let method = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let master = match stack_val(state, 2) {
        Val::Str(_) => Option::<String>::from_stack(state, 2)?,
        _ => None,
    };
    let mut sim = borrow_state_mut(state)?;
    if sim.party_group_active && sim.party_leader_index.is_none() {
        select_loot_method(&mut sim, &method, master.as_deref());
    }
    Ok(0)
}

/// Wrath compares the result with 1 and 0.
pub(super) fn get_pvp_desired(state: &mut LuaState) -> LuaResult<u32> {
    let desired = {
        let sim = borrow_state(state)?;
        sim.player.pvp_enabled && !sim.pvp_timer_running
    };
    state.push(Val::Num(if desired { 1.0 } else { 0.0 }));
    Ok(1)
}

/// `SetPVP(1)` flags the player. `SetPVP(nil)` keeps the flag and starts the countdown.
pub(super) fn set_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let enable = flag_argument(state, stack_val(state, 1));
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        match enable {
            true => flag_player(&mut sim),
            false => start_unflag_countdown(&mut sim),
        }
    };
    if changed {
        let player = create_string(state, "player");
        dispatch_event_now(state, "PLAYER_FLAGS_CHANGED", &[player])?;
        dispatch_event_now(state, "UNIT_FACTION", &[player])?;
    }
    Ok(0)
}

fn flag_player(sim: &mut SimState) -> bool {
    let changed = !sim.player.pvp_enabled || sim.pvp_timer_running;
    sim.player.pvp_enabled = true;
    sim.pvp_timer_running = false;
    changed
}

fn start_unflag_countdown(sim: &mut SimState) -> bool {
    let changed = sim.player.pvp_enabled && !sim.pvp_timer_running;
    if changed {
        sim.pvp_timer_running = true;
        sim.pvp_timer_deadline_ms = sim.cached_clock_ms().wrapping_add(PVP_UNFLAG_MS);
    }
    changed
}
