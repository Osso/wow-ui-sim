//! Supplied per-dungeon role restrictions read by `GetLFDRoleRestrictions`.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct RoleRestrictionsInput {
    lfd_role_restrictions: BTreeMap<u32, [bool; 3]>,
}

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

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGlobalObservations", supply)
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

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation: RoleRestrictionsInput = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid global observation: {error}")))?;
    borrow_state_mut(state)?.lfd_role_restrictions = observation.lfd_role_restrictions;
    Ok(0)
}
