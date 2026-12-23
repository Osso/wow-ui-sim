//! Graphics globals of the Retail model that read supplied provider data.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static, table_set_rust_fn_unpaired};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetGraphicsAPIs", get_graphics_apis)?;
    register_current_graphics_setting(state)
}

// INFERRED: the binding consumer only ever toggles 0 (normal) and 1 (raid);
// other values are rejected without mutation, matching the documented
// setting pair's two-value domain. Both rows carry the VERIFIED R88y flag
// 3, so registration routes through the shared flag-aware registrar.
fn register_current_graphics_setting(state: &mut LuaState) -> LuaResult<()> {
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

fn get_current_graphics_setting(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.current_graphics_setting;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn set_current_graphics_setting(state: &mut LuaState) -> LuaResult<u32> {
    let value = i32::from_stack(state, 1)?;
    if !(0..=1).contains(&value) {
        return Err(runtime_error(
            "SetCurrentGraphicsSetting: setting must be 0 or 1",
        ));
    }
    borrow_state_mut(state)?.current_graphics_setting = value;
    Ok(0)
}

// Graphics.lua:1221-1224. R88h106's saved reconstruction places Auto last.
fn get_graphics_apis(state: &mut LuaState) -> LuaResult<u32> {
    let names = borrow_state(state)?
        .video_capability_bytes
        .graphics
        .available_apis
        .clone();
    let count = names.len() as u32 + 1;
    for name in names
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("Auto"))
    {
        let value = create_string(state, name);
        state.push(value);
    }
    Ok(count)
}
