//! Supplied per-dungeon role restrictions read by `GetLFDRoleRestrictions`.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::Mists
            | ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "GetLFDRoleRestrictions", query)?;
    }
    Ok(())
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon_id = u32::from_stack(state, 1)?;
    let locked = borrow_state(state)?
        .lfd_role_restrictions
        .get(&dungeon_id)
        .copied()
        .unwrap_or_default();
    for value in locked {
        state.push(Val::Bool(value));
    }
    Ok(3)
}
