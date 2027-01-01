use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const GLOBAL_NAME: &str = "IsNameReservationOnly";

pub fn is_name_reservation_only(state: &mut LuaState) -> LuaResult<u32> {
    let status_byte = borrow_state(state)?.name_reservation_feature_status;
    state.push(Val::Bool(status_byte != 0));
    Ok(1)
}
