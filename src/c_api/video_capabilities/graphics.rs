//! Retail graphics settings presentation, driven by supplied simulator capability data.
use std::collections::HashMap;

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static, table_set_rust_fn_unpaired};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsMonitor {
    pub name: String,
    pub primary: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsCapabilityInputs {
    /// Available native-style API names, excluding the trailing Auto choice.
    pub available_apis: Vec<String>,
    pub current_api: Option<String>,
    pub monitors: Vec<GraphicsMonitor>,
    /// Lowercase CVar names mapped to individually supported option values.
    /// These are demo capability inputs, not host GPU measurements.
    pub supported_options: HashMap<String, Vec<i32>>,
    /// Supplied quality-provider bytes keyed by lowercase option key and level.
    pub quality_option_codes: HashMap<(String, i32), u8>,
}

impl Default for GraphicsCapabilityInputs {
    fn default() -> Self {
        Self {
            available_apis: Vec::new(),
            current_api: None,
            monitors: Vec::new(),
            supported_options: demo_graphics_options(),
            quality_option_codes: HashMap::new(),
        }
    }
}

// INFERRED scenario: the simulator does not expose optional native hardware
// features, but can present ordinary texture filtering and disabled choices.
// The candidate values come from Graphics.lua:866,1029,1150,1169,1203,1521.
fn demo_graphics_options() -> HashMap<String, Vec<i32>> {
    [
        ("lowlatencymode", vec![0, 1]),
        ("msaaalphatest", vec![0]),
        ("texturefilteringmode", vec![0, 1, 2, 3, 4, 5]),
        ("shadowrt", vec![0]),
        ("vrsvalar", vec![0]),
        ("gxcompatoptionalgpufeatures", vec![0]),
        ("gxcompatasyncshadercompilation", vec![0]),
        ("gxcompatcommandlistmultithreading", vec![0]),
        ("gxcompatworksubmitoptimizations", vec![0]),
    ]
    .into_iter()
    .map(|(name, values)| (name.into(), values))
    .collect()
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetGraphicsCVarValueForQualityLevel",
        quality_preset_value,
    )?;
    register_capability_queries(state)
}

fn register_capability_queries(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "IsGraphicsCVarValueSupported",
        is_option_supported,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "IsGraphicsSettingValueSupported",
        quality_option_code,
    )?;
    table_set_rust_fn_static(state, state.global, "GetGraphicsAPIs", get_graphics_apis)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetCurrentGraphicsAPI",
        get_current_graphics_api,
    )?;
    table_set_rust_fn_static(state, state.global, "GetMonitorCount", get_monitor_count)?;
    table_set_rust_fn_static(state, state.global, "GetMonitorName", get_monitor_name)?;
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

const PRESET_COUNT: usize = 10;
// INFERRED on PTR: these are Retail 70688 rows. The component table is native
// client data, not a public DB2 table, so no PTR rows can be generated.
const PRESET_STEPS: &[(&str, [u8; PRESET_COUNT])] =
    include!("../../../data/retail-70688-graphics-preset-projection.rs");

// R88h240: out-of-range levels return no values and unknown names return zero.
fn quality_preset_value(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    let level = i32::from_stack(state, 2)?;
    let raid = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    if !(0..PRESET_COUNT as i32).contains(&level) {
        return Ok(0);
    }
    let step = project_quality_step(&key, level as usize, raid);
    state.push(Val::Num(f64::from(step)));
    Ok(1)
}

fn project_quality_step(key: &str, level: usize, raid: bool) -> u8 {
    let prefix = if raid { "raidGraphics" } else { "graphics" };
    if !key.starts_with(prefix) {
        return 0;
    }
    PRESET_STEPS
        .iter()
        .find(|(name, _)| *name == key)
        .map_or(0, |(_, steps)| steps[level])
}

// R88h232 VERIFIED (70688): the ordinary path returns its provider byte as a number.
// INFERRED: with no supplied provider row, make no capability claim.
fn quality_option_code(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?.to_ascii_lowercase();
    let level = i32::from_stack(state, 2)?;
    let code = borrow_state(state)?
        .video_capability_bytes
        .graphics
        .quality_option_codes
        .get(&(key, level))
        .copied();
    let Some(code) = code else { return Ok(0) };
    state.push(Val::Num(f64::from(code)));
    Ok(1)
}

// INFERRED support policy R88h106: Graphics.lua's one-based ErrorMessages
// maps 1 to illegal and 2 to unsupported. Zero has no disabled message.
fn is_option_supported(state: &mut LuaState) -> LuaResult<u32> {
    let cvar = String::from_stack(state, 1)?.to_ascii_lowercase();
    let value = i32::from_stack(state, 2)?;
    let inputs = borrow_state(state)?;
    let result = match inputs
        .video_capability_bytes
        .graphics
        .supported_options
        .get(&cvar)
    {
        Some(options) if options.contains(&value) => 0,
        Some(_) => 2,
        None => 1,
    };
    drop(inputs);
    state.push(Val::Num(f64::from(result)));
    Ok(1)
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

fn get_current_graphics_api(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?
        .video_capability_bytes
        .graphics
        .current_api
        .clone();
    let value = create_string(state, name.as_deref().unwrap_or("Unknown"));
    state.push(value);
    Ok(1)
}

fn get_monitor_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .video_capability_bytes
        .graphics
        .monitors
        .len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

// Graphics.lua:648-655 expects a name and primary flag. No supplied index -> nil.
fn get_monitor_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let inputs = borrow_state(state)?;
    let monitors = &inputs.video_capability_bytes.graphics.monitors;
    let monitor = index.checked_sub(1).and_then(|i| monitors.get(i)).cloned();
    drop(inputs);
    let Some(monitor) = monitor else { return Ok(0) };
    let name = create_string(state, &monitor.name);
    state.push(name);
    state.push(Val::Bool(monitor.primary));
    Ok(2)
}
