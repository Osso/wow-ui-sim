//! INFERRED (R88h129): an explicitly supplied bulletin-board reply. Native service timing is UNKNOWN.
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, read_input, register_methods,
};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::table_set_static;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::scenario_observations::bulletin::Bulletin;
use sim_base::c_api::scenario_observations::bulletin::Member;
use sim_base::c_api::scenario_observations::bulletin::Neighborhood;

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let bulletin: Option<Bulletin> = read_input(state)?;
    borrow_state_mut(state)?.scenario_observations.bulletin = bulletin;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    // HousingNeighborhoodUIDocumentation.lua:72–78,232–239,299–306,369–398.
    register_methods(
        state,
        "C_HousingNeighborhood",
        &[
            ("RequestNeighborhoodInfo", request_info),
            ("RequestNeighborhoodRoster", request_roster),
            ("GetCurrentNeighborhoodTextureSuffix", texture_suffix),
        ],
    )
}

fn request_info(state: &mut LuaState) -> LuaResult<u32> {
    let bulletin = borrow_state(state)?.scenario_observations.bulletin.clone();
    if let Some(bulletin) = bulletin {
        let info = neighborhood_table(state, &bulletin.info);
        fire_named_event_state(state, "NEIGHBORHOOD_INFO_UPDATED", &[info]);
    }
    Ok(0)
}

fn request_roster(state: &mut LuaState) -> LuaResult<u32> {
    publish_roster(state)?;
    Ok(0)
}

pub fn publish_roster(state: &mut LuaState) -> LuaResult<()> {
    let bulletin = borrow_state(state)?.scenario_observations.bulletin.clone();
    if let Some(bulletin) = bulletin {
        let info = neighborhood_table(state, &bulletin.info);
        let members = create_table(state);
        for (i, member) in bulletin.members.iter().enumerate() {
            let member = member_table(state, member);
            set_table_array(state, members, i as i64 + 1, member);
        }
        fire_named_event_state(state, "UPDATE_BULLETIN_BOARD_ROSTER", &[info, members]);
    }
    Ok(())
}

pub fn publish_member_type(
    state: &mut LuaState,
    player: &str,
    resident_type: i32,
) -> LuaResult<()> {
    let player = create_string(state, player);
    let payload = [player, Val::Num(f64::from(resident_type))];
    dispatch_event_now(state, "UPDATE_BULLETIN_BOARD_MEMBER_TYPE", &payload)
}

pub fn publish_statuses(state: &mut LuaState) -> LuaResult<()> {
    let bulletin = borrow_state(state)?.scenario_observations.bulletin.clone();
    let saved_top = state.top;
    let statuses = create_table(state);
    state.push(statuses);
    for (i, member) in bulletin.iter().flat_map(|b| &b.members).enumerate() {
        let status = create_table(state);
        set_table_array(state, statuses, i as i64 + 1, status);
        text(state, status, "playerGUID", &member.player_guid);
        number(state, status, "residentType", member.resident_type);
        table_set_static(state, status, "isOnline", Val::Bool(member.is_online));
    }
    let result = dispatch_event_now(state, "UPDATE_BULLETIN_BOARD_ROSTER_STATUSES", &[statuses]);
    state.top = saved_top;
    result
}

/// False without a resident of that plot.
pub fn remove_resident_of_plot(state: &LuaState, plot_id: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(bulletin) = sim.scenario_observations.bulletin.as_mut() else {
        return Ok(false);
    };
    let before = bulletin.members.len();
    bulletin.members.retain(|member| member.plot_id != plot_id);
    Ok(bulletin.members.len() < before)
}

/// False when the player is no resident.
pub fn set_resident_type(state: &LuaState, player: &str, resident_type: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let bulletin = sim.scenario_observations.bulletin.as_mut();
    let Some(member) = bulletin.and_then(|bulletin| bulletin.member(player)) else {
        return Ok(false);
    };
    member.resident_type = resident_type;
    Ok(true)
}

/// Gives the previous owners, or nothing when the player is no resident.
pub fn transfer_ownership(state: &LuaState, player: &str) -> LuaResult<Option<Vec<String>>> {
    let mut sim = borrow_state_mut(state)?;
    let bulletin = sim.scenario_observations.bulletin.as_mut();
    Ok(bulletin.and_then(|bulletin| bulletin.transfer_to(player)))
}

fn texture_suffix(state: &mut LuaState) -> LuaResult<u32> {
    let suffix = borrow_state(state)?
        .scenario_observations
        .bulletin
        .as_ref()
        .map(|b| b.texture_suffix.clone())
        .unwrap_or_default();
    let value = create_string(state, &suffix);
    state.push(value);
    Ok(1)
}

fn text(state: &mut LuaState, table: Val, key: &'static str, value: &str) {
    let value = create_string(state, value);
    table_set_static(state, table, key, value);
}

fn number(state: &mut LuaState, table: Val, key: &'static str, value: i32) {
    table_set_static(state, table, key, Val::Num(f64::from(value)));
}

fn neighborhood_table(state: &mut LuaState, info: &Neighborhood) -> Val {
    let table = create_table(state);
    text(state, table, "neighborhoodName", &info.neighborhood_name);
    text(state, table, "neighborhoodGUID", &info.neighborhood_guid);
    text(state, table, "ownerGUID", &info.owner_guid);
    number(state, table, "neighborhoodType", info.neighborhood_type);
    number(
        state,
        table,
        "neighborhoodOwnerType",
        info.neighborhood_owner_type,
    );
    if let Some(value) = info.suggestion_reason {
        number(state, table, "suggestionReason", value);
    }
    if let Some(value) = &info.owner_name {
        text(state, table, "ownerName", value);
    }
    if let Some(value) = &info.location_name {
        text(state, table, "locationName", value);
    }
    table
}

fn member_table(state: &mut LuaState, member: &Member) -> Val {
    let table = create_table(state);
    text(state, table, "playerGUID", &member.player_guid);
    text(state, table, "residentName", &member.resident_name);
    number(state, table, "residentType", member.resident_type);
    number(state, table, "plotID", member.plot_id);
    table_set_static(state, table, "isOnline", Val::Bool(member.is_online));
    if let Some(value) = member.subdivision {
        number(state, table, "subdivision", value);
    }
    table
}
