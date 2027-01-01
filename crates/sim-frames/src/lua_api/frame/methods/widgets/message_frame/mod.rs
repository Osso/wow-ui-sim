use sim_base::lua_api::frame::methods::widgets::message_frame::METHODS;
mod getters;

use crate::lua_bridge::table_set_rust_fn;
pub(super) use getters::clear;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub fn register_message_frame(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    Ok(())
}
