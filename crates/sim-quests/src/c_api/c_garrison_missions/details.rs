//! What the row of a mission adds to the supplied mission.

use super::chance::ABOVE_CAPS;
use super::party::required_followers;
use crate::c_api::c_garrison_followers::abilities::mechanic;
use crate::c_api::c_garrison_followers::identity::id_text;
use crate::c_api::c_garrison_followers::info::COMBAT_ALLY_MISSION;
use crate::c_api::c_garrison_followers::model::is_max_level;
use crate::c_api::c_garrison_mission_lists::{GarrisonMission, publish_mission};
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{push_number, push_optional_text, required_id};
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::methods::{borrow_state, table_set};
use crate::lua_bridge::FromStack;
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use serde_json::{Value, json};
use sim_data::garrison_missions::Mission;

const RARE: u32 = 0x1;
const EXHAUSTING: u32 = 0x4;
/// Garrison followers and ships, whose missions need all their followers.
const FULL_PARTY_TYPES: [u32; 2] = [1, 2];

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetBasicMissionInfo", basic_info),
    ("GetMissionLink", mission_link),
    ("GetMissionTexture", mission_texture),
    ("AllowMissionStartAboveSoftCap", allows_start_above_cap),
    ("GetAllBonusAbilityEffects", all_bonus_effects),
    ("ShowFollowerNameInErrorMessage", only_required_follower),
    ("GetShipDeathAnimInfo", |state| {
        for id in SHIP_RESULT_EFFECTS {
            push_number(state, id);
        }
        Ok(SHIP_RESULT_EFFECTS.len() as u32)
    }),
];

/// The visual and the sound of a ship that is destroyed, survives or is saved. VERIFIED (answer
/// 523-C): the visuals. INFERRED: the sounds are those of the visual kits; 58041 has none.
const SHIP_RESULT_EFFECTS: [u32; 6] = [58040, 51557, 58041, 0, 58041, 0];

/// Whether the mission names one follower only, and its ID. VERIFIED (answer 523-E): one value for
/// more than one follower.
fn only_required_follower(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.ShowFollowerNameInErrorMessage(missionRecID)";
    let followers = required_followers(required_id(state, usage)?);
    state.push(Val::Bool(followers.len() == 1));
    if followers.len() > 1 {
        return Ok(1);
    }
    push_number(state, followers.first().copied().unwrap_or(0));
    Ok(2)
}

fn basic_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mission = borrow_state(state)?
        .garrison_mission_lists
        .mission(id)
        .cloned();
    let Some(mission) = mission else {
        return Ok(0);
    };
    let info = publish_mission(state, &mission)?;
    state.push(info);
    Ok(1)
}

/// INFERRED: a mission of garrison followers or ships starts with a full party, any other one
/// with at least one follower that is no troop.
pub(super) fn required_champions(follower_type: u32, max_followers: u32) -> u32 {
    if FULL_PARTY_TYPES.contains(&follower_type) {
        max_followers
    } else {
        1
    }
}

/// Adds the fields of the row and of the party to the table of a mission.
pub(in crate::c_api) fn add_details(
    state: &mut LuaState,
    table: Val,
    mission: &GarrisonMission,
    has_bonus_effect: bool,
) -> LuaResult<()> {
    let rows = garrison_catalogue::missions();
    let Some(row) = rows.and_then(|rows| rows.missions.get(&mission.mission_id)) else {
        return Ok(());
    };
    let mut fields = row_fields(row, mission);
    fields["followers"] = json!(assigned_ids(state, mission.mission_id)?);
    fields["hasBonusEffect"] = json!(has_bonus_effect);
    if let (true, Some(started_at)) = (mission.in_progress, mission.started_at) {
        fields["timeLeftSeconds"] = json!(mission.seconds_left(server_time_seconds() as i64));
        fields["missionEndTime"] = json!(started_at + mission.duration_seconds as i64);
    }
    let required = required_followers(mission.mission_id);
    if !required.is_empty() {
        fields["requiredChampions"] = json!(required);
    }
    set_fields(state, table, fields);
    Ok(())
}

fn row_fields(row: &Mission, mission: &GarrisonMission) -> Value {
    let max_followers = mission.max_followers.unwrap_or(row.max_followers);
    let given_scalar = mission.encounter_icon_info.as_ref();
    let kinds = garrison_catalogue::missions().map(|rows| &rows.mission_types);
    let kind = kinds.and_then(|kinds| kinds.get(&row.mission_type));
    let filled = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    json!({
        "description": row.description,
        "location": row.location,
        "locTextureKit": filled(&row.texture_kit),
        "isMaxLevel": is_max_level(mission.follower_type_id, mission.level),
        "iLevel": row.item_level,
        "numFollowers": max_followers,
        "requiredChampionCount": required_champions(mission.follower_type_id, max_followers),
        "requiredSuccessChance": 0,
        "isRare": row.flags & RARE != 0,
        "isZoneSupport": row.flags & COMBAT_ALLY_MISSION != 0,
        "areaID": row.area_id,
        "cost": row.cost,
        "basecost": row.cost,
        "costCurrencyTypesID": row.cost_currency,
        "overmaxRewards": [],
        "mapPosX": row.map_x,
        "mapPosY": row.map_y,
        "canStart": mission.is_offered(),
        "offeredGarrMissionTextureID": row.offer_position_id,
        "type": kind.map(|kind| &kind.name),
        "typeAtlas": kind.and_then(|kind| filled(&kind.atlas)),
        "missionScalar": given_scalar.map_or(row.auto_scalar, |info| info.mission_scalar),
    })
}

fn set_fields(state: &mut LuaState, table: Val, fields: Value) {
    let Value::Object(fields) = fields else {
        unreachable!("the fields of a mission are an object")
    };
    for (key, value) in fields.iter().filter(|(_, value)| !value.is_null()) {
        let value = allocate_lua_value_from_json(state, value);
        table_set(state, table, key, value);
    }
}

fn assigned_ids(state: &LuaState, mission_id: u32) -> LuaResult<Vec<String>> {
    let sim = borrow_state(state)?;
    let mut assigned: Vec<_> = sim.garrison_followers.on_mission(mission_id).collect();
    assigned.sort_by_key(|own| own.mission.map(|place| place.order));
    Ok(assigned.iter().map(|own| id_text(own.db_id)).collect())
}

/// The values of the deployment that the row gives.
pub(in crate::c_api) fn deployment_fields(mission: &GarrisonMission) -> Value {
    let rows = garrison_catalogue::missions();
    let Some(row) = rows.and_then(|rows| rows.missions.get(&mission.mission_id)) else {
        return json!({});
    };
    let environment = mechanic(row.environment_mechanic_type);
    json!({
        "location": row.location,
        "environment": environment.map(|kind| &kind.name),
        "environmentDesc": environment.map(|kind| &kind.description),
        "environmentTexture": environment.map_or(0, |kind| kind.icon),
        "locTextureKit": row.texture_kit,
        "isExhausting": row.flags & EXHAUSTING != 0,
    })
}

/// VERIFIED (answer 523-B): one nil when the mission has no link. INFERRED: without the ID of
/// the mission of the player there is none.
fn mission_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let link = {
        let sim = borrow_state(state)?;
        let Some(mission) = sim.garrison_mission_lists.mission(id) else {
            return Ok(0);
        };
        mission.instance_id.map(|instance| {
            let name = &mission.name;
            format!("|cffffff00|Hgarrmission:{id}:{instance:016x}|h[{name}]|h|r")
        })
    };
    push_optional_text(state, link.as_deref());
    Ok(1)
}

fn mission_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = garrison_catalogue::missions();
    let Some(position) = rows.and_then(|rows| rows.offer_positions.get(&id)) else {
        return Ok(0);
    };
    push_optional_text(state, Some(&position.texture_kit));
    push_number(state, position.x);
    push_number(state, position.y);
    Ok(3)
}

fn allows_start_above_cap(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = garrison_catalogue::followers();
    let kind = rows.and_then(|rows| rows.follower_types.get(&id));
    state.push(Val::Bool(
        kind.is_some_and(|kind| kind.flags & ABOVE_CAPS != 0),
    ));
    Ok(1)
}

/// VERIFIED (answer 523-B): no values for an unknown type; anything that is no number reads as 0.
/// The simulated server starts no bonus area, so the list has no entry.
fn all_bonus_effects(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1).unwrap_or(0);
    let rows = garrison_catalogue::followers();
    if !rows.is_some_and(|rows| rows.follower_types.contains_key(&id)) {
        return Ok(0);
    }
    let list = allocate_lua_value_from_json(state, &json!([]));
    state.push(list);
    Ok(1)
}
