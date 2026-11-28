//! Supplied task and availability observations for the original initiative UI.

use super::model::{InitiativeTaskInfo, NeighborhoodInitiativeInfo};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetNeighborhoodInitiativeTask", set_task)?
        .set_function("SetNeighborhoodInitiativeEnabled", set_enabled)
}

fn set_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(runtime_error(
            "SetNeighborhoodInitiativeEnabled: expected boolean",
        ));
    };
    borrow_state_mut(state)?.housing.initiative.enabled = Some(enabled);
    dispatch_event_now(state, "NEIGHBORHOOD_INITIATIVE_UPDATED", &[])?;
    Ok(0)
}

fn set_task(state: &mut LuaState) -> LuaResult<u32> {
    let neighborhood = String::from_stack(state, 1)?;
    let task = read_task(state)?;
    if neighborhood.is_empty() {
        return Err(runtime_error(
            "SetNeighborhoodInitiativeTask: empty neighborhood",
        ));
    }
    {
        let mut sim = borrow_state_mut(state)?;
        let record = sim
            .housing
            .initiative
            .neighborhoods
            .entry(neighborhood.clone())
            .or_insert_with(|| NeighborhoodInitiativeInfo {
                neighborhood_guid: neighborhood,
                ..Default::default()
            });
        record.tasks.retain(|existing| existing.id != task.id);
        record.tasks.push(task);
    }
    dispatch_event_now(state, "NEIGHBORHOOD_INITIATIVE_UPDATED", &[])?;
    Ok(0)
}

fn read_task(state: &LuaState) -> LuaResult<InitiativeTaskInfo> {
    let Val::Num(id) = stack_val(state, 2) else {
        return Err(runtime_error(
            "SetNeighborhoodInitiativeTask: expected numeric task ID",
        ));
    };
    let Val::Bool(completed) = stack_val(state, 4) else {
        return Err(runtime_error(
            "SetNeighborhoodInitiativeTask: expected boolean completion",
        ));
    };
    let task_name = String::from_stack(state, 3)?;
    if !(1.0..=f64::from(i32::MAX)).contains(&id) || id.fract() != 0.0 || task_name.is_empty() {
        return Err(runtime_error(
            "SetNeighborhoodInitiativeTask: invalid task ID or name",
        ));
    }
    Ok(InitiativeTaskInfo {
        id: id as i32,
        task_name,
        completed,
        ..Default::default()
    })
}
