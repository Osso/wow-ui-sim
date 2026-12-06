//! Supplied celebration records and pending extra-action requests.
use super::{borrow_state, borrow_state_mut, read_input, register_methods};
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PartyPoseInfo {
    #[serde(rename = "partyPoseID")]
    party_pose_id: u32,
    #[serde(rename = "mapID")]
    map_id: u32,
    #[serde(rename = "widgetSetID")]
    widget_set_id: Option<u32>,
    #[serde(rename = "victoryModelSceneID")]
    victory_model_scene_id: u32,
    #[serde(rename = "defeatModelSceneID")]
    defeat_model_scene_id: u32,
    #[serde(rename = "victorySoundKitID")]
    victory_sound_kit_id: u32,
    #[serde(rename = "defeatSoundKitID")]
    defeat_sound_kit_id: u32,
    ui_texture_kit: Option<String>,
    title_text: Option<String>,
    extra_button_text: Option<String>,
    flags: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PoseEntry {
    info: PartyPoseInfo,
    has_extra_action: bool,
}

#[derive(Debug, Default)]
pub(super) struct PartyPoseState {
    catalog: Vec<PoseEntry>,
    extra_action_requests: Vec<u32>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // PartyPoseUIDocumentation.lua:11,21,37,53 (Retail and Forever).
    register_methods(
        state,
        "C_PartyPose",
        &[
            ("ExtraAction", extra_action),
            ("GetPartyPoseInfoByID", by_id),
            ("GetPartyPoseInfoByMapID", by_map),
            ("HasExtraAction", has_extra_action),
        ],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPartyPoseCatalog", supply)?
        .set_function("GetPartyPoseExtraActionRequests", requests)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog: Vec<PoseEntry> = read_input(state)?;
    let mut ids = HashSet::new();
    let mut maps = HashSet::new();
    for entry in &catalog {
        if !ids.insert(entry.info.party_pose_id) || !maps.insert(entry.info.map_id) {
            return Err(runtime_error("duplicate party pose ID or map ID"));
        }
    }
    borrow_state_mut(state)?.scenario_observations.party_pose = PartyPoseState {
        catalog,
        extra_action_requests: Vec::new(),
    };
    Ok(0)
}

fn by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    project_pose(state, |info| info.party_pose_id == id)
}

fn by_map(state: &mut LuaState) -> LuaResult<u32> {
    let map = u32::from_stack(state, 1)?;
    project_pose(state, |info| info.map_id == map)
}

fn project_pose(state: &mut LuaState, matches: impl Fn(&PartyPoseInfo) -> bool) -> LuaResult<u32> {
    let info = borrow_state(state)?
        .scenario_observations
        .party_pose
        .catalog
        .iter()
        .find(|entry| matches(&entry.info))
        .map(|entry| entry.info.clone());
    let Some(info) = info else { return Ok(0) };
    let table = allocate_lua_value_from_json(state, &serde_json::json!(info));
    state.push(table);
    Ok(1)
}

impl PartyPoseState {
    fn allows_extra_action(&self, id: u32) -> bool {
        self.catalog
            .iter()
            .any(|entry| entry.info.party_pose_id == id && entry.has_extra_action)
    }
}

fn has_extra_action(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let allowed = borrow_state(state)?
        .scenario_observations
        .party_pose
        .allows_extra_action(id);
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn extra_action(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let pose = &mut sim.scenario_observations.party_pose;
    if pose.allows_extra_action(id) {
        pose.extra_action_requests.push(id);
    }
    Ok(0)
}

fn requests(state: &mut LuaState) -> LuaResult<u32> {
    let requests = borrow_state(state)?
        .scenario_observations
        .party_pose
        .extra_action_requests
        .clone();
    super::numbers(state, requests)
}
