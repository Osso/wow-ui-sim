//! INFERRED window-size queries backed by the simulator's physical display.
use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::{create_table, table_set, table_set_num};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
#[cfg(not(feature = "client-wrath"))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;

#[cfg(not(feature = "client-wrath"))]
#[derive(Clone, Debug)]
pub struct GxAdapterInfoDetails {
    pub name: String,
    pub is_low_power: bool,
    pub is_external: bool,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-wrath")]
    {
        let globals = state.global;
        table_set_rust_fn_static(state, globals, "GetScreenResolutions", screen_resolutions)
    }
    #[cfg(not(feature = "client-wrath"))]
    register_window_sizes(state)
}

#[cfg(not(feature = "client-wrath"))]
fn register_window_sizes(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_VideoOptions")?;
    table_set_rust_fn_static(state, namespace, "GetCurrentGameWindowSize", current_size)?;
    table_set_rust_fn_static(state, namespace, "GetDefaultGameWindowSize", current_size)?;
    table_set_rust_fn_static(state, namespace, "GetGameWindowSizes", available_sizes)?;
    table_set_rust_fn_static(state, namespace, "SetGameWindowSize", set_size)?;
    table_set_rust_fn_static(state, namespace, "GetGxAdapterInfo", adapter_info)
}

fn current_dimensions(state: &LuaState) -> LuaResult<(f32, f32)> {
    let model = borrow_state(state)?;
    Ok((model.physical_screen_width, model.physical_screen_height))
}

/// The stock 3.3.5 `UIParent.lua` and `VideoOptionsPanels.lua` read one `WxH` text per resolution.
#[cfg(feature = "client-wrath")]
fn screen_resolutions(state: &mut LuaState) -> LuaResult<u32> {
    let (width, height) = current_dimensions(state)?;
    let text = create_string(state, &format!("{width:.0}x{height:.0}"));
    state.push(text);
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn make_size(state: &mut LuaState, width: f32, height: f32) -> Val {
    let size = create_table(state);
    table_set(state, size, "x", Val::Num(f64::from(width)));
    table_set(state, size, "y", Val::Num(f64::from(height)));
    size
}

#[cfg(not(feature = "client-wrath"))]
fn current_size(state: &mut LuaState) -> LuaResult<u32> {
    let (width, height) = current_dimensions(state)?;
    let size = make_size(state, width, height);
    state.push(size);
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn available_sizes(state: &mut LuaState) -> LuaResult<u32> {
    let (width, height) = current_dimensions(state)?;
    let size = make_size(state, width, height);
    let sizes = create_table(state);
    let Val::Table(sizes_ref) = sizes else {
        unreachable!("create_table returns a table")
    };
    table_set_num(state, sizes_ref, 1.0, size);
    state.push(Val::Table(sizes_ref));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn default_gx_adapter_info() -> Vec<GxAdapterInfoDetails> {
    vec![GxAdapterInfoDetails {
        // INFERRED R88bx: use a descriptive simulator host adapter until aso
        // provides evidence for live wgpu adapter naming and classification.
        name: "Simulator Graphics Adapter".to_owned(),
        is_low_power: false,
        is_external: false,
    }]
}

#[cfg(not(feature = "client-wrath"))]
fn adapter_info(state: &mut LuaState) -> LuaResult<u32> {
    let adapters = borrow_state(state)?.gx_adapter_info.clone();
    let results = create_table(state);
    let Val::Table(results) = results else {
        unreachable!("create_table returns a table")
    };
    for (index, adapter) in adapters.iter().enumerate() {
        let entry = create_table(state);
        let name = create_string(state, &adapter.name);
        table_set(state, entry, "name", name);
        table_set(state, entry, "isLowPower", Val::Bool(adapter.is_low_power));
        table_set(state, entry, "isExternal", Val::Bool(adapter.is_external));
        table_set_num(state, results, (index + 1) as f64, entry);
    }
    state.push(Val::Table(results));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn set_size(state: &mut LuaState) -> LuaResult<u32> {
    let width = f64::from_stack(state, 1)?;
    let height = f64::from_stack(state, 2)?;
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err(runtime_error(
            "window dimensions must be finite and positive",
        ));
    }
    crate::lua_api::set_display_size_from_lua(state, width as f32, height as f32)?;
    Ok(0)
}
