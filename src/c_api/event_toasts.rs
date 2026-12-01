//! Supplied records for the original event toast manager and its level-up links.

use std::collections::{HashMap, VecDeque};

use rilua::{LuaResult, runtime_error, vm::state::LuaState};
use serde::Deserialize;
use serde_json::Value;

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct ToastSnapshot {
    queue: VecDeque<Value>,
    levels: HashMap<i32, Vec<Value>>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetEventToastSnapshot", set_snapshot)
}

fn set_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let snapshot: ToastSnapshot = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetEventToastSnapshot: {error}")))?;
    let current = &mut borrow_state_mut(state)?.scenario_observations.event_toasts;
    current.queue = snapshot.queue;
    current.levels = snapshot.levels;
    Ok(0)
}
