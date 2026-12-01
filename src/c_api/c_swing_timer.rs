//! Forever 70707 SwingTimerDocumentation.lua:5–37, 55–64 (R88h132).
//! The host supplies range observations; native distance rules are unknown.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SWING_TYPES: usize = 3;

#[derive(Debug, Clone, Default)]
pub(crate) struct SwingRangeState {
    enabled: [bool; SWING_TYPES],
    observations: [Option<(String, bool)>; SWING_TYPES],
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_SwingTimer")?;
    table_set_rust_fn_static(state, namespace, "EnableRangeCheck", enable_check)?;
    table_set_rust_fn_static(state, namespace, "IsTargetWithinSwingRange", target_range)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSwingTargetRange", supply_target_range)
}

fn read_swing_type(state: &LuaState) -> LuaResult<usize> {
    let swing = u32::from_stack(state, 1)? as usize;
    if swing < SWING_TYPES {
        Ok(swing)
    } else {
        Err(runtime_error("expected a PlayerSwingType (0, 1 or 2)"))
    }
}

fn enable_check(state: &mut LuaState) -> LuaResult<u32> {
    let swing = read_swing_type(state)?;
    let enabled = bool::from_stack(state, 2)?;
    borrow_state_mut(state)?.swing_range.enabled[swing] = enabled;
    Ok(0)
}

fn target_range(state: &mut LuaState) -> LuaResult<u32> {
    let swing = read_swing_type(state)?;
    let observed = {
        let sim = borrow_state(state)?;
        sim.current_target
            .as_ref()
            .filter(|target| target.is_enemy)
            .zip(sim.swing_range.observations[swing].as_ref())
            .filter(|(target, (guid, _))| target.guid == *guid)
            .map(|(_, (_, in_range))| *in_range)
    };
    state.push(observed.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn supply_target_range(state: &mut LuaState) -> LuaResult<u32> {
    let swing = read_swing_type(state)?;
    let distance = Option::<bool>::from_stack(state, 2)?;
    let active = {
        let mut sim = borrow_state_mut(state)?;
        let target = sim.current_target.as_ref().filter(|target| target.is_enemy);
        let observation = target
            .zip(distance)
            .map(|(target, in_range)| (target.guid.clone(), in_range));
        let changed = sim.swing_range.observations[swing] != observation;
        sim.swing_range.observations[swing] = observation;
        changed && sim.swing_range.enabled[swing]
    };
    if active {
        dispatch_event_now(
            state,
            "PLAYER_SWING_RANGE_UPDATE",
            &[
                Val::Num(swing as f64),
                Val::Bool(distance.unwrap_or(false)),
                Val::Bool(distance.is_some()),
            ],
        )?;
    }
    Ok(0)
}
