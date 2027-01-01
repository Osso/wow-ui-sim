use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub fn argument_table(state: &LuaState, index: i32) -> LuaResult<GcRef<Table>> {
    match stack_val(state, index) {
        Val::Table(table) => Ok(table),
        _ => Err(rilua::stdlib::type_error(
            state,
            index as usize - 1,
            "table",
        )),
    }
}
