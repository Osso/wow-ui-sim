//! Virtual controller configuration and output state (Retail and Forever).
use super::gamepad_configuration::ConfigId;
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_api::script_helpers::fire_named_event_state;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::{FromStack, TableBuilder};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::{LuaResult, RustFn, Val, runtime_error, vm::state::LuaState};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::c_api::gamepad_runtime::VirtualDevice;

mod config;

pub(crate) fn encode_identity(state: &mut LuaState, table: Val, name: &str, label: &str) {
    let name = create_string(state, name);
    table_set_static(state, table, "name", name);
    let label = create_string(state, label);
    table_set_static(state, table, "labelStyle", label);
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_GamePad",
        &[
            ("GetActiveDeviceID", active_device_id),
            ("GetConfig", get_config),
            ("SetConfig", set_config),
            ("DeleteConfig", delete_config),
            ("ApplyConfigs", apply_configs),
            ("GetLedColor", get_led_color),
            ("SetLedColor", set_led_color),
            ("ClearLedColor", clear_led_color),
            ("SetVibration", set_vibration),
            ("StopVibration", stop_vibration),
        ],
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetVirtualGamepad", supply_device)?
        .set_function("GetVirtualGamepadVibration", vibration_output)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn supply_device(state: &mut LuaState) -> LuaResult<u32> {
    let device: Option<VirtualDevice> = read_input(state)?;
    if let Some(device) = &device {
        validate_channels(device.default_led)?;
    }
    let mut sim = borrow_state_mut(state)?;
    let gamepad = &mut sim.gamepad_runtime;
    gamepad.device = device;
    gamepad.led_override = None;
    gamepad.vibrations.clear();
    Ok(0)
}

fn active_device_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.gamepad_runtime.active_id();
    // INFERRED: zero represents the absence of a supplied virtual device.
    state.push(Val::Num(f64::from(id.unwrap_or(0))));
    Ok(1)
}

fn get_config(state: &mut LuaState) -> LuaResult<u32> {
    let id = config::read_id(state, stack_val(state, 1))?;
    let record = borrow_state(state)?
        .gamepad_runtime
        .configs
        .get(&id)
        .cloned();
    let value = record.as_ref().map_or(Val::Nil, |record| {
        allocate_lua_value_from_json(state, record)
    });
    state.push(value);
    Ok(1)
}

fn set_config(state: &mut LuaState) -> LuaResult<u32> {
    let (id, record) = config::read_config(state, stack_val(state, 1))?;
    let mut sim = borrow_state_mut(state)?;
    if !sim.gamepad_configuration_ids.contains(&id) {
        sim.gamepad_configuration_ids.push(id.clone());
    }
    sim.gamepad_runtime.configs.insert(id, record);
    Ok(0)
}

fn delete_config(state: &mut LuaState) -> LuaResult<u32> {
    let id = config::read_id(state, stack_val(state, 1))?;
    let mut sim = borrow_state_mut(state)?;
    sim.gamepad_configuration_ids.retain(|other| other != &id);
    sim.gamepad_runtime.configs.remove(&id);
    Ok(0)
}

fn apply_configs(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let gamepad = &mut sim.gamepad_runtime;
        gamepad.applied = gamepad.configs.clone();
    }
    fire_named_event_state(state, "GAME_PAD_CONFIGS_CHANGED", &[]);
    Ok(0)
}

fn get_led_color(state: &mut LuaState) -> LuaResult<u32> {
    let channels = borrow_state(state)?.gamepad_runtime.led();
    let mixin = crate::c_api::c_ui_color::find_color_mixin(state)?;
    let color = create_table(state);
    let Val::Table(reference) = color else {
        unreachable!()
    };
    state.push(color);
    crate::c_api::c_ui_color::copy_mixin_members(state, mixin, reference)?;
    for (key, channel) in ["r", "g", "b"].into_iter().zip(channels) {
        table_set_static(state, color, key, Val::Num(channel));
    }
    Ok(1)
}

fn set_led_color(state: &mut LuaState) -> LuaResult<u32> {
    let color = config::read_color(state, stack_val(state, 1))?;
    validate_channels(color)?;
    borrow_state_mut(state)?.gamepad_runtime.led_override = Some(color);
    Ok(0)
}

fn validate_channels(color: [f64; 3]) -> LuaResult<()> {
    if color.iter().any(|channel| !(0.0..=1.0).contains(channel)) {
        return Err(runtime_error("gamepad LED channels must be in [0, 1]"));
    }
    Ok(())
}

fn clear_led_color(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.gamepad_runtime.led_override = None;
    Ok(0)
}

fn set_vibration(state: &mut LuaState) -> LuaResult<u32> {
    let kind = config::read_string(state, stack_val(state, 1))?;
    let intensity = config::read_number(state, stack_val(state, 2))?;
    if !(0.0..=1.0).contains(&intensity) {
        return Err(runtime_error(
            "gamepad vibration intensity must be in [0, 1]",
        ));
    }
    let mut sim = borrow_state_mut(state)?;
    let outputs = &mut sim.gamepad_runtime.vibrations;
    if intensity == 0.0 {
        outputs.remove(&kind);
    } else {
        outputs.insert(kind, intensity);
    }
    Ok(0)
}

fn stop_vibration(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.gamepad_runtime.vibrations.clear();
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn vibration_output(state: &mut LuaState) -> LuaResult<u32> {
    let kind = config::read_string(state, stack_val(state, 1))?;
    let intensity = borrow_state(state)?
        .gamepad_runtime
        .vibrations
        .get(&kind)
        .copied();
    state.push(Val::Num(intensity.unwrap_or(0.0)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn read_input<T: serde::de::DeserializeOwned>(state: &mut LuaState) -> LuaResult<T> {
    let json = String::from_stack(state, 1)?;
    serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid scenario observation: {error}")))
}

pub(super) fn register_methods(
    state: &mut LuaState,
    namespace: &'static str,
    methods: &[(&'static str, RustFn)],
) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, namespace)?;
    for &(name, handler) in methods {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}
