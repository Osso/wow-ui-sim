//! Torghast (Jailer's Tower) probe globals backed by `SimState.torghast`.
//!
//! Migrates 1 entry off `GLOBAL_FALSE_STUBS`:
//!
//! - `IsInJailersTower()` → true when `torghast.active`
//! - `IsOnGroundFloorInJailersTower()` → true when `torghast.active && torghast.floor == 1`

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn is_in_jailers_tower(state: &mut LuaState) -> LuaResult<u32> {
    let result = borrow_state(state)?.torghast.active;
    state.push(Val::Bool(result));
    Ok(1)
}

fn is_on_ground_floor_in_jailers_tower(state: &mut LuaState) -> LuaResult<u32> {
    let result = {
        let sim = borrow_state(state)?;
        sim.torghast.active && sim.torghast.floor == 1
    };
    state.push(Val::Bool(result));
    Ok(1)
}

/// The first locked layer has the lowest number of its row.
#[cfg(modern_retail_api)]
const SECOND_ROW_LAYER: i32 = 4;
#[cfg(modern_retail_api)]
const THIRD_ROW_LAYER: i32 = 7;

/// `IsJailersTowerLayerTimeLocked(layerLevel)` gives the lock text, or nothing.
/// VERIFIED (clean-room answer 508): the rows and the text names. INFERRED: zero values
/// without a lock.
#[cfg(modern_retail_api)]
fn is_jailers_tower_layer_time_locked(state: &mut LuaState) -> LuaResult<u32> {
    let layer = <i32 as crate::lua_bridge::FromStack>::from_stack(state, 1)?;
    let name = {
        let sim = borrow_state(state)?;
        if !sim.player.present || layer < SECOND_ROW_LAYER {
            None
        } else if layer < THIRD_ROW_LAYER {
            (sim.torghast.second_row_locked)
                .then_some("JAILERS_TOWER_LAYER_PICKER_SECOND_ROW_LOCKED")
        } else {
            (sim.torghast.third_row_locked).then_some("JAILERS_TOWER_LAYER_PICKER_THIRD_ROW_LOCKED")
        }
    };
    let Some(name) = name else {
        return Ok(0);
    };
    let text = crate::c_api::global_val(state, name);
    state.push(text);
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsInJailersTower", is_in_jailers_tower)?;
    LuaApiMut::register_function(
        lua,
        "IsOnGroundFloorInJailersTower",
        is_on_ground_floor_in_jailers_tower,
    )?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(
        lua,
        "IsJailersTowerLayerTimeLocked",
        is_jailers_tower_layer_time_locked,
    )?;
    Ok(())
}
