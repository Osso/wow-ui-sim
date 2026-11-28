//! Host-supplied Forever raw devices; no hardware polling or mapping inference.
// GamePadDocumentation.lua:125,182,424 (Forever 70707).
use super::{
    borrow_state, borrow_state_mut, create_string, create_table, numbers, read_input,
    register_methods, set_table_array,
};
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::HashSet;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawDevice {
    #[serde(rename = "deviceID")]
    id: u32,
    name: String,
    #[serde(rename = "vendorID")]
    vendor_id: u32,
    #[serde(rename = "productID")]
    product_id: u32,
    raw_buttons: Vec<bool>,
    raw_axes: Vec<f64>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let devices: Vec<RawDevice> = read_input(state)?;
    let mut ids = HashSet::new();
    if devices.iter().any(|device| !ids.insert(device.id)) {
        return Err(runtime_error("duplicate gamepad device ID"));
    }
    borrow_state_mut(state)?
        .scenario_observations
        .gamepad_raw_devices = devices;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_GamePad",
        &[
            ("GetAllDeviceIDs", device_ids),
            ("GetDeviceRawState", device_raw_state),
        ],
    )
}

fn device_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = borrow_state(state)?
        .scenario_observations
        .gamepad_raw_devices
        .iter()
        .map(|device| device.id)
        .collect();
    numbers(state, ids)
}

fn device_raw_state(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let device = borrow_state(state)?
        .scenario_observations
        .gamepad_raw_devices
        .iter()
        .find(|device| device.id == id)
        .cloned();
    let Some(device) = device else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let row = create_table(state);
    state.push(row);
    encode_device(state, row, &device);
    Ok(1)
}

fn encode_device(state: &mut LuaState, row: Val, device: &RawDevice) {
    let name = create_string(state, &device.name);
    table_set_static(state, row, "name", name);
    for (field, number) in [
        ("vendorID", f64::from(device.vendor_id)),
        ("productID", f64::from(device.product_id)),
        ("rawButtonCount", device.raw_buttons.len() as f64),
        ("rawAxisCount", device.raw_axes.len() as f64),
    ] {
        table_set_static(state, row, field, Val::Num(number));
    }
    encode_values(
        state,
        row,
        "rawButtons",
        device.raw_buttons.iter().copied().map(Val::Bool),
    );
    encode_values(
        state,
        row,
        "rawAxes",
        device.raw_axes.iter().copied().map(Val::Num),
    );
}

fn encode_values(
    state: &mut LuaState,
    row: Val,
    key: &'static str,
    values: impl Iterator<Item = Val>,
) {
    let array = create_table(state);
    table_set_static(state, row, key, array);
    for (index, value) in values.enumerate() {
        set_table_array(state, array, index as i64 + 1, value);
    }
}
