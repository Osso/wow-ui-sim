//! Retail and Forever source-location exclusions and capture for `CreateTexture` and `CreateFrame`.

use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::xml::FrameXml;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::table_security::{can_access_secrets, is_secret_value, unwrap_secret};
use rilua::vm::closure::Closure;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub const ADD_SOURCE_LOCATION_EXCLUDE: &str = "AddSourceLocationExclude";
const ADD_SOURCE_LOCATION_EXCLUDE_USAGE: &str = "Usage: AddSourceLocationExclude(fileName)";
const UNKNOWN_SOURCE_FILE: &str = "UnknownFile";
const SOURCE_LINE_MODULUS: u32 = 65_536;

fn records_sources() -> bool {
    crate::client_profile::registers_retail_12_1_models()
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
}

/// A frame of an XML element keeps the line of the element; for a child of a template it is the
/// line in the template, also below `CreateFrame` (upstream suite: `WowlessErrorQueue`). With the
/// file lookup on, the native text is not known and the frame keeps the folder of its addon.
pub fn record_element_line(sim: &mut SimState, frame_id: u64, element: &FrameXml) {
    let Some(line) = element.source_line.filter(|_| records_sources()) else {
        return;
    };
    if sim.cvars.get_bool("enableSourceLocationLookup") {
        return;
    }
    if let Some(frame) = sim.widgets.get_mut_visual(frame_id) {
        frame.source_location = Some(format!("{UNKNOWN_SOURCE_FILE}:{line}"));
    }
}

pub fn capture_source_location(
    state: &LuaState,
    object_type_name: Option<&str>,
) -> LuaResult<Option<String>> {
    if object_type_name.is_some() || !records_sources() {
        return Ok(None);
    }

    let sim = borrow_state(state)?;
    if !sim.cvars.get_bool("enableSourceLocationLookup") {
        return Ok(Some(format!("{UNKNOWN_SOURCE_FILE}:0")));
    }
    Ok(Some(select_source_location(
        state,
        &sim.source_location_exclusions,
    )))
}

pub fn add_source_location_exclude(state: &mut LuaState) -> LuaResult<u32> {
    let exclusion = read_exclusion_argument(state)?;
    if !exclusion.is_empty() {
        borrow_state_mut(state)?
            .source_location_exclusions
            .push(exclusion);
    }
    Ok(0)
}

fn read_exclusion_argument(state: &LuaState) -> LuaResult<Vec<u8>> {
    let value = read_untainted_exclusion_argument(state)?;
    let bytes = convert_exclusion_value(state, value)?;
    let length = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    Ok(bytes[..length].to_vec())
}

fn read_untainted_exclusion_argument(state: &LuaState) -> LuaResult<Val> {
    let value = stack_val(state, 1);
    if is_secret_value(state, value) && !can_access_secrets(state) {
        return Err(exclusion_argument_error(
            "Secret values are only allowed during untainted execution for this argument.",
        ));
    }
    unwrap_secret(state, value).map_err(|_| {
        exclusion_argument_error(
            "Secret values are only allowed during untainted execution for this argument.",
        )
    })
}

fn convert_exclusion_value(state: &LuaState, value: Val) -> LuaResult<Vec<u8>> {
    match value {
        Val::Str(string) => state
            .gc
            .string_arena
            .get(string)
            .map(|string| string.data().to_vec())
            .ok_or_else(|| usage_error(state, 1, ADD_SOURCE_LOCATION_EXCLUDE_USAGE)),
        Val::Num(_) => Ok(format!("{value}").into_bytes()),
        _ => Err(exclusion_argument_error(ADD_SOURCE_LOCATION_EXCLUDE_USAGE)),
    }
}

fn exclusion_argument_error(reason: &str) -> rilua::LuaError {
    runtime_error(format!(
        "bad argument #1 to '{ADD_SOURCE_LOCATION_EXCLUDE}' ({reason})"
    ))
}

/// Select the first non-excluded Lua file frame at the creation site.
pub(crate) fn select_source_location(state: &LuaState, exclusions: &[Vec<u8>]) -> String {
    let frame_count = state.call_stack.len().min(state.ci.saturating_add(1));
    for frame_index in (0..frame_count).rev() {
        let Some((source, line)) = file_source_for_frame(state, frame_index) else {
            continue;
        };
        if exclusions
            .iter()
            .any(|exclusion| source.as_bytes().ends_with(exclusion))
        {
            continue;
        }

        let Some(file) = source.strip_prefix('@') else {
            continue;
        };
        if file.is_empty() {
            continue;
        }
        let line = if line > 0 {
            line % SOURCE_LINE_MODULUS
        } else {
            0
        };
        return format!("{file}:{line}");
    }

    format!("{UNKNOWN_SOURCE_FILE}:0")
}

fn file_source_for_frame(state: &LuaState, frame_index: usize) -> Option<(String, u32)> {
    let frame = state.call_stack.get(frame_index)?;
    if !frame.is_lua {
        return None;
    }
    let Val::Function(closure_ref) = state.stack_get(frame.func) else {
        return None;
    };
    let Closure::Lua(closure) = state.gc.closures.get(closure_ref)? else {
        return None;
    };

    let source = closure.proto.source.split('\0').next().unwrap_or_default();
    if !source.starts_with('@') {
        return None;
    }
    let line_info = &closure.proto.line_info;
    let line = if frame.saved_pc > 0 && frame.saved_pc <= line_info.len() {
        line_info[frame.saved_pc - 1]
    } else {
        line_info.first().copied().unwrap_or(0)
    };
    Some((source.to_owned(), line))
}
