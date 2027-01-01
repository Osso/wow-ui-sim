use crate::lua_api::methods::{borrow_state_mut, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
pub use sim_base::c_api::ui_widget_manager::unit_context::ProcessingUnit;

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "RegisterUnitForWidgetUpdates",
        register_unit,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "UnregisterUnitForWidgetUpdates",
        unregister_unit,
    )?;
    table_set_rust_fn_static(state, namespace, "SetProcessingUnit", set_processing_unit)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetProcessingUnitGuid",
        set_processing_guid,
    )
}

fn read_unit(state: &LuaState, nilable: bool) -> LuaResult<Option<String>> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    match value {
        Val::Nil if nilable => Ok(None),
        Val::Str(_) => val_to_string(state, value)
            .map(Some)
            .ok_or_else(|| runtime_error("unit must be UTF-8")),
        Val::Num(_) => Ok(Some(format!("{value}"))),
        _ => Err(runtime_error("unit must be a string")),
    }
}

fn read_registration(state: &LuaState) -> LuaResult<(String, bool)> {
    let token = read_unit(state, false)?.ok_or_else(|| runtime_error("unit must be a string"))?;
    let guid = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let is_guid = !matches!(guid, Val::Nil | Val::Bool(false));
    Ok((token, is_guid))
}

fn register_unit(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_registration(state)?;
    let mut sim = borrow_state_mut(state)?;
    let context = &mut sim.ui_widget_inputs.unit_context;
    if key.1 {
        *context
            .guid_registration_counts
            .entry(key.0.clone())
            .or_default() += 1;
    }
    context.registrations.insert(key);
    Ok(0)
}

fn unregister_unit(state: &mut LuaState) -> LuaResult<u32> {
    let key = read_registration(state)?;
    let mut sim = borrow_state_mut(state)?;
    let context = &mut sim.ui_widget_inputs.unit_context;
    if key.1 {
        let Some(count) = context.guid_registration_counts.get_mut(&key.0) else {
            return Ok(0);
        };
        *count -= 1;
        if *count > 0 {
            return Ok(0);
        }
        context.guid_registration_counts.remove(&key.0);
    }
    context.registrations.remove(&key);
    Ok(0)
}

fn set_processing_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_unit(state, true)?.map(ProcessingUnit::Token);
    borrow_state_mut(state)?
        .ui_widget_inputs
        .unit_context
        .processing_unit = unit;
    Ok(0)
}

fn set_processing_guid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_unit(state, true)?.map(ProcessingUnit::Guid);
    borrow_state_mut(state)?
        .ui_widget_inputs
        .unit_context
        .processing_unit = unit;
    Ok(0)
}
