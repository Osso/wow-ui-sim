use crate::lua_api::methods::table_get;
use rilua::Val;
use rilua::vm::state::LuaState;
pub const FIELDS: &str = "fields";

pub fn public_fields(state: &mut LuaState, backing: Val) -> Val {
    table_get(state, backing, FIELDS)
}
