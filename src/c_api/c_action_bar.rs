use crate::client_profile::ACTIVE;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_combat::c_api::c_action_bar::action_texture_path;
use sim_combat::c_api::c_action_bar::is_interrupt_action;
use sim_combat::c_api::c_action_bar::register_extended_action_query;
use sim_combat::c_api::c_action_bar::should_show_keyring;
pub(crate) use sim_combat::c_api::c_action_bar::unregister_action_ui_button;

pub(crate) fn register_profile_methods(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::ClientProfile;
    if crate::client_profile::is_active_retail_12_1_5() {
        return register_interrupt_query(state);
    }
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let namespace = crate::c_api::helpers::ensure_namespace(state, "C_ActionBar")?;
    // Forever ActionBarFrameDocumentation.lua:972 declares the same supplied capability.
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        namespace,
        "ShouldShowKeyring",
        should_show_keyring,
    )?;
    register_extended_action_query(state, namespace)
}

// Retail ActionBarFrameDocumentation.lua:794–808.
fn register_interrupt_query(state: &mut LuaState) -> LuaResult<()> {
    super::register_namespace_function_from_r88y(
        state,
        "C_ActionBar",
        "IsInterruptAction",
        is_interrupt_action,
    )
}
