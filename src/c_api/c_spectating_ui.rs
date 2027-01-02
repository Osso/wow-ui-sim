use super::c_store_glue::publish_namespace;
use crate::client_profile::ACTIVE;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::security::secure_env::set_secure_env_key_state;
pub(crate) use sim_combat::c_api::c_spectating_ui::register;
pub(crate) use sim_combat::c_api::c_spectating_ui::register_admin;
use sim_combat::c_api::c_spectating_ui::{MEMBERS, NAMESPACE};

/// The login and character screens do not have the namespace (clean-room answer 311).
pub(crate) fn update_screen_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    if !is_glue {
        return publish_namespace(state, NAMESPACE, MEMBERS);
    }
    LuaApiMut::set_global_val(state, NAMESPACE, Val::Nil)?;
    set_secure_env_key_state(state, NAMESPACE, Val::Nil)
}
