//! Gamepad interaction preference stores a resolved identity, not a moving alias.
#[cfg(modern_retail_api)]
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use rilua::{LuaApiMut, LuaResult, vm::state::LuaState};

#[cfg(modern_retail_api)]
pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(
            lua.state_mut(),
            "SetPreferredGamepadInteractTarget",
            set_preferred_target,
        )?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn set_preferred_target(state: &mut LuaState) -> LuaResult<u32> {
    let token = Option::<String>::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.preferred_gamepad_interact_guid = token
        .as_deref()
        .and_then(|token| resolve_unit_snapshot(&sim, token))
        .map(|unit| unit.guid);
    Ok(0)
}
