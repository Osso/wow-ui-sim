use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::table_set_rust_fn_unpaired;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_system::c_api::video_capabilities::current_setting::get_current_graphics_setting;
use sim_system::c_api::video_capabilities::current_setting::set_current_graphics_setting;

// INFERRED: the binding consumer only ever toggles 0 (normal) and 1 (raid);
// other values are rejected without mutation, matching the documented
// setting pair's two-value domain. Both rows carry the VERIFIED R88y flag
// 3, so registration routes through the shared flag-aware registrar.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_current_graphics_setting_member(
        state,
        "GetCurrentGraphicsSetting",
        get_current_graphics_setting,
    )?;
    register_current_graphics_setting_member(
        state,
        "SetCurrentGraphicsSetting",
        set_current_graphics_setting,
    )
}

fn register_current_graphics_setting_member(
    state: &mut LuaState,
    name: &'static str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    let flag = crate::c_api::verified_r88y_flag("_G", name)
        .ok_or_else(|| runtime_error(format!("R88y has no VERIFIED flag for _G.{name}")))?;
    let (publish_global, publish_secure) =
        crate::lua_api::globals::security::native_registration_destinations(flag);
    if publish_global {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    if publish_secure
        && let Val::Table(secureenv_ref) =
            crate::lua_api::methods::registry_get(state, "__secureenv")
    {
        table_set_rust_fn_unpaired(state, secureenv_ref, name, function)?;
    }
    Ok(())
}
