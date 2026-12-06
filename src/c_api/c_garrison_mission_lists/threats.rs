//! Supplied mission threat observations for the original mission-list hover.
use super::mission_by_argument;
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub(super) struct ThreatInputs {
    pub missions: HashMap<u32, MissionThreats>,
    player_garrison_type: Option<u32>,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MissionThreats {
    enemies: Vec<MissionEnemy>,
    bonus_mechanic_ids: Vec<u32>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MissionEnemy {
    mechanics: Vec<MissionMechanic>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MissionMechanic {
    #[serde(rename = "mechanicTypeID")]
    mechanic_type_id: u32,
    icon: u32,
    name: String,
    factor: f64,
    description: String,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, handler) in [
        ("GetMissionDeploymentInfo", get_deployment as rilua::RustFn),
        ("GetMissionBonusAbilityEffects", get_bonus_effects),
        ("GetFollowers", get_followers),
        ("IsPlayerInGarrison", is_player_in_garrison),
    ] {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetGarrisonMissionThreats", set_mission_threats)?
        .set_function("SetPlayerGarrisonType", set_player_garrison_type)
}

fn set_mission_threats(state: &mut LuaState) -> LuaResult<u32> {
    let mission = mission_by_argument(state)?
        .ok_or_else(|| runtime_error("SetGarrisonMissionThreats: unknown mission"))?;
    let input = String::from_stack(state, 2)?;
    let supplied: MissionThreats = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetGarrisonMissionThreats: {error}")))?;
    borrow_state_mut(state)?
        .garrison_mission_lists
        .threat_inputs
        .missions
        .insert(mission.mission_id, supplied);
    Ok(0)
}

fn get_deployment(state: &mut LuaState) -> LuaResult<u32> {
    let Some(mission) = mission_by_argument(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let threats = read_threats(state, mission.mission_id)?;
    // Only supplied deployment detail is known. An omitted enemy list is empty
    // in this scenario model; no location or environment is invented.
    let value = allocate_lua_value_from_json(
        state,
        &json!({"xp": mission.xp, "enemies": threats.enemies}),
    );
    state.push(value);
    Ok(1)
}

fn get_bonus_effects(state: &mut LuaState) -> LuaResult<u32> {
    let mission_id = u32::from_stack(state, 1)?;
    let threats = read_threats(state, mission_id)?;
    let rows: Vec<_> = threats
        .bonus_mechanic_ids
        .into_iter()
        .map(|id| json!({"mechanicTypeID":id}))
        .collect();
    let value = allocate_lua_value_from_json(state, &json!(rows));
    state.push(value);
    Ok(1)
}

fn read_threats(state: &LuaState, mission_id: u32) -> LuaResult<MissionThreats> {
    Ok(borrow_state(state)?
        .garrison_mission_lists
        .threat_inputs
        .missions
        .get(&mission_id)
        .cloned()
        .unwrap_or_default())
}

fn get_followers(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = u32::from_stack(state, 1)?;
    let count = borrow_state(state)?
        .garrison_landing_page
        .follower_count(follower_type);
    // Count zero establishes an empty roster. A nonzero count alone supplies
    // no follower identities or abilities, so that detailed roster is unknown.
    let value = if count == 0 {
        create_table(state)
    } else {
        Val::Nil
    };
    state.push(value);
    Ok(1)
}

fn set_player_garrison_type(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = Option::<u32>::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .garrison_mission_lists
        .threat_inputs
        .player_garrison_type = garrison_type;
    Ok(0)
}

fn is_player_in_garrison(state: &mut LuaState) -> LuaResult<u32> {
    let garrison_type = u32::from_stack(state, 1)?;
    let current = borrow_state(state)?
        .garrison_mission_lists
        .threat_inputs
        .player_garrison_type;
    state.push(Val::Bool(current == Some(garrison_type)));
    Ok(1)
}
