//! Camelot targeting-mode session; target selection is an explicit host observation.
use super::{FromStack, borrow_state_mut, register_methods};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

#[derive(Debug, Default)]
pub(super) struct Targeting {
    filter: Option<u32>,
    active: bool,
    selected: bool,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_filters(state)?;
    register_methods(
        state,
        "C_GamepadTargeting",
        &[
            ("SetFilter", set_filter),
            ("Enable", enable),
            ("Disable", disable),
        ],
    )
}

fn register_filters(state: &mut LuaState) -> LuaResult<()> {
    let enums = crate::c_api::ensure_namespace(state, "Enum")?;
    let filters =
        crate::c_api::ensure_namespace_table_field(state, enums, "GamepadTargetingFilters")?;
    for (name, value) in [("Hostile", 0.0), ("Friendly", 1.0), ("All", 2.0)] {
        crate::c_api::set_namespace_member(state, Val::Table(filters), name, Val::Num(value))?;
    }
    Ok(())
}

// VERIFIED: Forever GamepadTargetingDocumentation.lua defines Hostile=0, Friendly=1, All=2.
fn read_filter(state: &LuaState) -> LuaResult<u32> {
    let filter = u32::from_stack(state, 1)?;
    if filter > 2 {
        return Err(runtime_error("invalid GamepadTargetingFilters value"));
    }
    Ok(filter)
}

fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = read_filter(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .gamepad_targeting
        .filter = Some(filter);
    Ok(0)
}

fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let mode = &mut sim.scenario_observations.gamepad_targeting;
    mode.active = true;
    mode.selected = false;
    Ok(0)
}

fn disable(state: &mut LuaState) -> LuaResult<u32> {
    let selected = {
        let mut sim = borrow_state_mut(state)?;
        let mode = &mut sim.scenario_observations.gamepad_targeting;
        mode.active = false;
        std::mem::take(&mut mode.selected)
    };
    state.push(Val::Bool(selected));
    Ok(1)
}

pub(super) fn observe_selection(state: &mut LuaState) -> LuaResult<u32> {
    let filter = read_filter(state)?;
    let mut sim = borrow_state_mut(state)?;
    let mode = &mut sim.scenario_observations.gamepad_targeting;
    if mode.active && (mode.filter == Some(filter) || mode.filter == Some(2)) {
        mode.selected = true;
    }
    Ok(0)
}
