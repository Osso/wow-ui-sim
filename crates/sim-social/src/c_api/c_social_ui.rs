use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// INFERRED simulator mapping: the native feature-policy byte is fixed at one.
const SOCIAL_UI_FEATURE_POLICY_ENABLED: bool = true;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_SocialUI")?;
    table_set_rust_fn_static(state, namespace, "IsSystemEnabled", is_system_enabled)
}

fn is_system_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let cvar_enabled = borrow_state(state)?
        .cvars
        .cached_integer("socialUIEnabledClient")
        .unwrap_or(0)
        != 0;
    state.push(Val::Bool(cvar_enabled && SOCIAL_UI_FEATURE_POLICY_ENABLED));
    Ok(1)
}
