use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `SetInWorldUIVisibility(visible)` — currently a no-op compatibility shim.
pub fn set_in_world_ui_visibility(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<bool>::from_stack(state, 1)?;
    Ok(0)
}
