//! PTR 70493 supplied observations for LFGFrame.lua:1948,
//! Blizzard_SpellBookFrameTutorials.lua:111, Blizzard_PVPUI.lua:1242 and
//! RaidFrame.lua:44. Eligibility and boost lifetime are unknown.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
struct PtrGlobalObservations {
    party_lfg_backfill_allowed: bool,
    character_newly_boosted: bool,
    lfd_role_restrictions: BTreeMap<u32, [bool; 3]>,
    current_arena_season: u32,
    display_raid_roles_in_social_frame: bool,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    rilua::LuaApiMut::register_function(lua, "CanPartyLFGBackfill", can_party_lfg_backfill)?;
    rilua::LuaApiMut::register_function(lua, "IsCharacterNewlyBoosted", character_newly_boosted)?;
    rilua::LuaApiMut::register_function(lua, "GetCurrentArenaSeason", current_arena_season)?;
    rilua::LuaApiMut::register_function(
        lua,
        "ShouldDisplayRaidRolesInSocialFrame",
        display_raid_roles,
    )
}

/// Register the narrow admin setter on the `A_Admin` builder call chain.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGlobalObservations", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation: PtrGlobalObservations = serde_json::from_str(&json)
        .map_err(|error| rilua::runtime_error(format!("invalid global observation: {error}")))?;
    let mut sim = borrow_state_mut(state)?;
    sim.ptr_party_lfg_backfill_allowed = observation.party_lfg_backfill_allowed;
    sim.ptr_character_newly_boosted = observation.character_newly_boosted;
    sim.lfd_role_restrictions = observation.lfd_role_restrictions;
    sim.ptr_current_arena_season = observation.current_arena_season;
    sim.ptr_display_raid_roles_in_social_frame = observation.display_raid_roles_in_social_frame;
    Ok(0)
}

fn character_newly_boosted(state: &mut LuaState) -> LuaResult<u32> {
    let boosted = borrow_state(state)?.ptr_character_newly_boosted;
    state.push(Val::Bool(boosted));
    Ok(1)
}

fn can_party_lfg_backfill(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.ptr_party_lfg_backfill_allowed;
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn current_arena_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.ptr_current_arena_season;
    state.push(Val::Num(f64::from(season)));
    Ok(1)
}

fn display_raid_roles(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.ptr_display_raid_roles_in_social_frame;
    state.push(Val::Bool(enabled));
    Ok(1)
}
