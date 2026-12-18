//! Retail gamepad queries over virtual mapped identity and the existing CVar.

use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::helpers::ensure_namespace(state, "C_GamePad")?;
    table_set_rust_fn_static(state, namespace, "GetAllDeviceIDs", get_all_device_ids)?;
    table_set_rust_fn_static(state, namespace, "GetDeviceRawState", get_device_raw_state)?;
    #[cfg(feature = "client-retail")]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetDeviceMappedState",
        get_device_mapped_state,
    )?;
    table_set_rust_fn_static(state, namespace, "IsEnabled", is_enabled)?;
    #[cfg(modern_retail_api)]
    super::gamepad_configuration::register(state)?;
    Ok(())
}

fn get_all_device_ids(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (simulator mapping): no physical-device input means an empty list.
    let device_ids = create_table(state);
    state.push(device_ids);
    Ok(1)
}

fn get_device_raw_state(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (simulator mapping): no supplied device means no raw state.
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn get_device_mapped_state(state: &mut LuaState) -> LuaResult<u32> {
    let requested = crate::lua_bridge::stack_val(state, 1);
    let identity = {
        let sim = borrow_state(state)?;
        let gamepad = &sim.gamepad_runtime;
        gamepad
            .request_matches(requested)
            .then(|| gamepad.mapped_identity())
            .flatten()
    };
    let Some((name, label)) = identity else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let mapped = create_table(state);
    state.push(mapped);
    super::gamepad_runtime::encode_identity(state, mapped, &name, &label);
    encode_empty_samples(state, mapped);
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn encode_empty_samples(state: &mut LuaState, mapped: Val) {
    use crate::lua_api::methods::table_set_static;
    for (count, array) in [
        ("stickCount", "sticks"),
        ("buttonCount", "buttons"),
        ("axisCount", "axes"),
    ] {
        let samples = create_table(state);
        table_set_static(state, mapped, count, Val::Num(0.0));
        table_set_static(state, mapped, array, samples);
    }
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (simulator mapping): project the existing CVar, not hardware state.
    let enabled = borrow_state(state)?.cvars.get_bool("GamePadEnable");
    state.push(Val::Bool(enabled));
    Ok(1)
}
