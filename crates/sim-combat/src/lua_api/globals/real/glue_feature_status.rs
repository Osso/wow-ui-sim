use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_set;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    let glue = borrow_state(lua.state_mut())?.screen_kind.is_glue();
    if glue {
        lua.register_function("IsNameReservationOnly", is_name_reservation_only)?;
    } else {
        let state = lua.state_mut();
        table_set(
            state,
            Val::Table(state.global),
            "IsNameReservationOnly",
            Val::Nil,
        );
    }
    Ok(())
}

fn is_name_reservation_only(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .glue_feature_status
        .name_reservation_only;
    state.push(Val::Bool(value));
    Ok(1)
}
