//! INFERRED simulator-local, printable layout exchange. The native share
//! encoding is not established by the generated Edit Mode table declarations.
use super::{EditModeValue, copy_lua_value, value_to_lua};
use crate::lua_api::methods::create_string;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use base64::{Engine, engine::general_purpose::STANDARD};
use flate2::{Compression, read::ZlibDecoder, write::ZlibEncoder};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, runtime_error};
use std::io::{Read, Write};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail and Forever EditModeManagerDocumentation.lua:11–39.
    table_set_rust_fn_static(state, namespace, "ConvertLayoutInfoToString", export)?;
    table_set_rust_fn_static(state, namespace, "ConvertStringToLayoutInfo", import)
}

fn export(state: &mut LuaState) -> LuaResult<u32> {
    let layout = copy_lua_value(state, stack_val(state, 1))?;
    if !valid_layout(&layout) {
        return Err(runtime_error(
            "ConvertLayoutInfoToString requires EditModeLayoutInfo",
        ));
    }
    let encoded = encode(&layout).map_err(|error| runtime_error(error.to_string()))?;
    let result = create_string(state, &encoded);
    state.push(result);
    Ok(1)
}

fn import(state: &mut LuaState) -> LuaResult<u32> {
    let encoded = String::from_stack(state, 1)?;
    let Some(layout) = decode(&encoded).filter(valid_layout) else {
        return Ok(0);
    };
    let result = value_to_lua(state, &layout)?;
    state.push(result);
    Ok(1)
}

fn valid_layout(layout: &EditModeValue) -> bool {
    matches!(layout.field("layoutName"), Some(EditModeValue::String(_)))
        && matches!(layout.field("layoutType"), Some(EditModeValue::Number(_)))
        && matches!(layout.field("systems"), Some(EditModeValue::Table(_)))
}

fn encode(layout: &EditModeValue) -> std::io::Result<String> {
    let mut writer = ZlibEncoder::new(Vec::new(), Compression::best());
    serde_json::to_writer(&mut writer, layout)?;
    writer.flush()?;
    // Local version for this codec; not a claim about the native grammar.
    Ok(format!("1 {}", STANDARD.encode(writer.finish()?)))
}

fn decode(encoded: &str) -> Option<EditModeValue> {
    let (version, payload) = encoded.split_once(' ')?;
    if version != "1" {
        return None;
    }
    let bytes = STANDARD.decode(payload).ok()?;
    // Bound decompression of externally pasted text to one MiB of layout data.
    let mut reader = ZlibDecoder::new(bytes.as_slice()).take(1_048_577);
    let mut json = Vec::new();
    reader.read_to_end(&mut json).ok()?;
    if json.len() > 1_048_576 {
        return None;
    }
    serde_json::from_slice(&json).ok()
}
