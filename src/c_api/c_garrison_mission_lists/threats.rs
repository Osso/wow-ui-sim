//! Supplied mission threat observations for the original mission-list hover.
use super::mission_by_argument;
use crate::c_api::c_garrison_followers::info::owned_info;
use crate::c_api::c_garrison_followers::model::{FollowerRow, OwnedFollower};
use crate::c_api::c_garrison_followers::reads::owned_of_type;
use crate::c_api::c_garrison_missions::details::deployment_fields;
use crate::c_api::c_garrison_missions::encounters::encounter_list;
use crate::c_api::garrison_catalogue::followers;
use crate::c_api::helpers::{allocate_lua_value_from_json, set_table_array};
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sim_data::garrison_followers::Catalogue;
use std::collections::{HashMap, HashSet};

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
        ("GetAllEncounterThreats", get_all_threats),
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
    let mut fields = deployment_fields(&mission);
    fields["xp"] = json!(mission.xp);
    let value = allocate_lua_value_from_json(state, &fields);
    // Supplied enemies win over the ones of the rows.
    let enemies = if threats.enemies.is_empty() {
        encounter_list(state, mission.mission_id)
    } else {
        allocate_lua_value_from_json(state, &json!(threats.enemies))
    };
    table_set_static(state, value, "enemies", enemies);
    state.push(value);
    Ok(1)
}

/// `GarrMechanicType.Category` of the threats of a mission.
const THREAT: u32 = 2;

/// `GetAllEncounterThreats(followerType)`: the threats that the followers of the type can counter, with the weight
/// of the first ability against each. VERIFIED (clean room 657, 12). UNKNOWN: the order; the stock frame sorts them.
fn get_all_threats(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetAllEncounterThreats(followerType)";
    let follower_type = usage_integer(state, usage)?;
    let rows = followers().map_or_else(Vec::new, |rows| threats_of(rows, follower_type));
    let value = allocate_lua_value_from_json(state, &json!(rows));
    state.push(value);
    Ok(1)
}

fn threats_of(rows: &Catalogue, follower_type: i32) -> Vec<serde_json::Value> {
    let mut seen = HashSet::new();
    let of_type = rows.effects.iter().filter(|effect| {
        let ability = rows.abilities.get(&effect.ability_id);
        ability.is_some_and(|ability| i64::from(ability.follower_type) == i64::from(follower_type))
    });
    let threats = of_type.filter_map(|effect| {
        let mechanic = rows.mechanics.get(&effect.mechanic_id)?;
        let is_new = mechanic.category == THREAT && seen.insert(effect.mechanic_id);
        is_new.then(|| {
            let icon = (mechanic.icon != 0).then_some(mechanic.icon);
            json!({"id": effect.mechanic_id, "name": mechanic.name, "icon": icon, "factor": effect.base_weight})
        })
    });
    threats.collect()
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

pub(super) fn has_bonus_effect(state: &LuaState, mission_id: u32) -> LuaResult<bool> {
    read_threats(state, mission_id).map(|threats| !threats.bonus_mechanic_ids.is_empty())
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
    let owned = owned_of_type(state, follower_type)?;
    if !owned.is_empty() {
        let roster = roster(state, &owned)?;
        state.push(roster);
        return Ok(1);
    }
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

fn roster(state: &mut LuaState, owned: &[(FollowerRow, OwnedFollower)]) -> LuaResult<Val> {
    let list = create_table(state);
    for (index, (of, follower)) in owned.iter().enumerate() {
        let info = owned_info(state, *of, follower)?;
        set_table_array(state, list, index as i64 + 1, info);
    }
    Ok(list)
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
