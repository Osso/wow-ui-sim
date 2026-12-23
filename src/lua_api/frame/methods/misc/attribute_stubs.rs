//! Methods that report whether the caller can change frame attributes.

use crate::lua_api::frame::methods::methods_helpers::can_change_attribute_for;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "CanChangeAttribute", can_change_attribute)?;
    Ok(())
}

pub fn can_change_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let allowed = can_change_attribute_for(state, id);
    state.push(Val::Bool(allowed));
    Ok(1)
}
