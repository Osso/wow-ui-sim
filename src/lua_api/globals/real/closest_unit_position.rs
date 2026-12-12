//! Closest creature or game object in the supplied scene positions;
//! UnitDocumentation.lua:34 (game object), :53 (creature).
use crate::c_api::scenario_observations::group_activity::closest_creature_position;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "ClosestUnitPosition", closest_position)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_game_object(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "ClosestGameObjectPosition",
        closest_game_object_position,
    )
}

#[cfg(feature = "client-wowforever")]
fn closest_game_object_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_position_id(state, "ClosestGameObjectPosition", "game object ID")?;
    let found = crate::c_api::scenario_observations::group_activity::closest_game_object_position(
        state, id,
    )?;
    push_position(state, found)
}

fn closest_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_position_id(state, "ClosestUnitPosition", "creature ID")?;
    let found = closest_creature_position(state, id)?;
    push_position(state, found)
}

fn read_position_id(state: &mut LuaState, function: &str, kind: &str) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(id) = value else {
        return Err(runtime_error(format!("{function} requires a {kind}")));
    };
    if !id.is_finite() || id.fract() != 0.0 || id < 0.0 || id > f64::from(u32::MAX) {
        return Err(runtime_error(format!(
            "{function} requires an integral {kind}"
        )));
    }
    Ok(id as u32)
}

fn push_position(state: &mut LuaState, found: Option<[f64; 3]>) -> LuaResult<u32> {
    let Some(position) = found else {
        return Ok(0);
    };
    for coordinate in position {
        crate::c_api::c_secrets::push_stat_number(state, coordinate)?;
    }
    Ok(3)
}
