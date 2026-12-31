//! Graphics settings queries of every client except Wrath, driven by supplied simulator
//! capability data.
use std::collections::HashMap;

use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsCapabilityInputs {
    /// Available native-style API names, excluding the trailing Auto choice.
    pub available_apis: Vec<String>,
    pub current_api: Option<String>,
    /// Lowercase CVar names mapped to individually supported option values.
    /// These are demo capability inputs, not host GPU measurements.
    pub supported_options: HashMap<String, Vec<i32>>,
    /// Codes of `IsGraphicsSettingValueSupported` that differ from a normal desktop, keyed by
    /// lowercase setting name and option index.
    pub quality_option_codes: HashMap<(String, i32), u8>,
}

impl Default for GraphicsCapabilityInputs {
    fn default() -> Self {
        Self {
            available_apis: Vec::new(),
            current_api: None,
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
    let queries: [(&str, rilua::RustFn); 4] = [
        ("GetGraphicsCVarValueForQualityLevel", quality_preset_value),
        ("IsGraphicsCVarValueSupported", is_option_supported),
        ("GetCurrentGraphicsAPI", get_current_graphics_api),
        ("GetGraphicsAPIs", get_graphics_apis),
    ];
    for (name, function) in queries {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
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

const PRESET_COUNT: usize = 10;
// INFERRED on PTR: these are Retail 70688 rows. The component table is native
// client data, not a public DB2 table, so no PTR rows can be generated.
const PRESET_STEPS: &[(&str, [u8; PRESET_COUNT])] =
    include!("../../../data/retail-70688-graphics-preset-projection.rs");

// INFERRED: Forever and the classic clients use the Retail steps.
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

// The result is an error code. INFERRED: 0 is supported, and Graphics.lua's one-based
// ErrorMessages maps 2 to unsupported. VERIFIED on Mists 5.5.4 and PTR 12.1.7 (clean room
// request 104): a number, and 0 for a CVar that is not in the client's list.
fn is_option_supported(state: &mut LuaState) -> LuaResult<u32> {
    let cvar = String::from_stack(state, 1)?.to_ascii_lowercase();
    let value = i32::from_stack(state, 2)?;
    let inputs = borrow_state(state)?;
    let supported = inputs
        .video_capability_bytes
        .graphics
        .supported_options
        .get(&cvar)
        .is_none_or(|options| options.contains(&value));
    drop(inputs);
    state.push(Val::Num(if supported { 0.0 } else { 2.0 }));
    Ok(1)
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
