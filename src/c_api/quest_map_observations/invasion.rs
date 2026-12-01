//! Supplied invasion details indexed separately from map membership.

use rilua::{LuaResult, Val, vm::state::LuaState};
use serde::Deserialize;

use crate::c_api::helpers::{ensure_namespace, global_val};
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, create_table_with_fields,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};

use super::valid_position;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct InvasionDetails {
    name: String,
    x: f64,
    y: f64,
    atlas_name: String,
    #[serde(rename = "rewardQuestID")]
    reward_quest_id: Option<i32>,
    seconds_left: Option<u32>,
}

impl InvasionDetails {
    pub(super) fn valid(&self) -> bool {
        valid_position(self.x, self.y)
            && !self.name.is_empty()
            && !self.atlas_name.is_empty()
            && self.reward_quest_id.is_none_or(|id| id > 0)
    }
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_InvasionInfo")?;
    table_set_rust_fn_static(state, namespace, "GetInvasionForUiMapID", invasion_for_map)?;
    table_set_rust_fn_static(state, namespace, "GetInvasionInfo", invasion_info)?;
    table_set_rust_fn_static(state, namespace, "GetInvasionTimeLeft", invasion_time_left)
}

fn invasion_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    let id = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .invasions
        .get(&map)
        .copied();
    state.push(optional_id(id));
    Ok(1)
}

fn optional_id(id: Option<i32>) -> Val {
    id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}

fn invasion_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let details = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .invasion_details
        .get(&id)
        .cloned();
    let Some(details) = details else {
        return Ok(0);
    };
    let factory = global_val(state, "CreateVector2D");
    let position =
        call_function_state(state, factory, &[Val::Num(details.x), Val::Num(details.y)])?;
    let name = create_string(state, &details.name);
    let atlas = create_string(state, &details.atlas_name);
    let reward = optional_id(details.reward_quest_id);
    let info = create_table_with_fields(
        state,
        &[
            ("invasionID", Val::Num(f64::from(id))),
            ("name", name),
            ("position", position),
            ("atlasName", atlas),
            ("rewardQuestID", reward),
        ],
    );
    state.push(info);
    Ok(1)
}

fn invasion_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let seconds = borrow_state(state)?
        .quest_log_entries
        .map_observations
        .invasion_details
        .get(&id)
        .and_then(|row| row.seconds_left);
    // R88h146: the native timer truncates whole seconds to minutes.
    let minutes = seconds.map_or(Val::Nil, |seconds| Val::Num(f64::from(seconds / 60)));
    state.push(minutes);
    Ok(1)
}
