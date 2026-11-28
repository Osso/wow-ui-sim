//! Observed axis and button mapping; no synthetic device mappings.
use super::{borrow_state, borrow_state_mut, create_string, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct GamepadBindings {
    axis_config_names: BTreeMap<u32, String>,
    buttons: BTreeMap<u32, ButtonMapping>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ButtonMapping {
    config_name: Option<String>,
    binding_name: Option<String>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let bindings: GamepadBindings = read_input(state)?;
    let mut names = BTreeSet::new();
    for binding in bindings
        .buttons
        .values()
        .filter_map(|button| button.binding_name.as_ref())
    {
        if !names.insert(binding) {
            return Err(runtime_error("duplicate gamepad button binding"));
        }
    }
    borrow_state_mut(state)?
        .scenario_observations
        .gamepad_bindings = bindings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // GamePadDocumentation.lua:32,47,62,77 (Retail and Forever).
    register_methods(
        state,
        "C_GamePad",
        &[
            ("AxisIndexToConfigName", axis_config_name),
            ("ButtonBindingToIndex", binding_index),
            ("ButtonIndexToBinding", button_binding),
            ("ButtonIndexToConfigName", button_config_name),
        ],
    )
}

fn axis_config_name(state: &mut LuaState) -> LuaResult<u32> {
    let axis = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .scenario_observations
        .gamepad_bindings
        .axis_config_names
        .get(&axis)
        .cloned();
    push_name(state, name)
}

fn binding_index(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let index = sim
        .scenario_observations
        .gamepad_bindings
        .buttons
        .iter()
        .find_map(|(index, button)| {
            (button.binding_name.as_deref() == Some(name.as_str())).then_some(*index)
        });
    drop(sim);
    state.push(index.map_or(Val::Nil, |index| Val::Num(f64::from(index))));
    Ok(1)
}

fn button_binding(state: &mut LuaState) -> LuaResult<u32> {
    button_name(state, |button| &button.binding_name)
}

fn button_config_name(state: &mut LuaState) -> LuaResult<u32> {
    button_name(state, |button| &button.config_name)
}

fn button_name(
    state: &mut LuaState,
    select: fn(&ButtonMapping) -> &Option<String>,
) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .scenario_observations
        .gamepad_bindings
        .buttons
        .get(&index)
        .and_then(|button| select(button).clone());
    push_name(state, name)
}

fn push_name(state: &mut LuaState, name: Option<String>) -> LuaResult<u32> {
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}
