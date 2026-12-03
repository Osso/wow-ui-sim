//! Closest creature in the supplied scene positions; UnitDocumentation.lua:53.
use crate::c_api::scenario_observations::group_activity::closest_creature_position;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "ClosestUnitPosition", closest_position)
}

fn closest_position(state: &mut LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(id) = value else {
        return Err(runtime_error("ClosestUnitPosition requires a creature ID"));
    };
    if !id.is_finite() || id.fract() != 0.0 || id < 0.0 || id > f64::from(u32::MAX) {
        return Err(runtime_error(
            "ClosestUnitPosition requires an integral creature ID",
        ));
    }
    let Some(position) = closest_creature_position(state, id as u32)? else {
        return Ok(0);
    };
    for coordinate in position {
        crate::c_api::c_secrets::push_stat_number(state, coordinate)?;
    }
    Ok(3)
}
