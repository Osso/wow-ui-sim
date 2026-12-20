//! Client string extensions operate on raw Lua bytes, not Unicode text.

use super::stdlib_arguments::usage_error;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::borrow::Cow;

const DEFAULT_TRIM_BYTES: &[u8] = b" \r\n\t";

pub(crate) fn register_trim_alias(lua: &mut rilua::Lua) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        // The shared bootstrap aliases string.trim to the registered strtrim.
        LuaApiMut::register_function(lua, "strtrim", trim_both)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        LuaApiMut::register_function(lua, "CalculateStringEditDistance", edit_distance)?;
    }
    let state = lua.state_mut();
    let key = state.gc.intern_string_static(b"string");
    let globals = state
        .gc
        .tables
        .get(state.global)
        .ok_or_else(|| runtime_error("global table has been collected"))?;
    let Val::Table(table) = globals.get_str(key, &state.gc.string_arena) else {
        return Err(runtime_error("string library is unavailable"));
    };
    table_set_rust_fn_static(state, table, "contains", contains)?;
    table_set_rust_fn_static(state, table, "startswith", starts_with)?;
    table_set_rust_fn_static(state, table, "endswith", ends_with)?;
    table_set_rust_fn_static(state, table, "ltrim", trim_left)?;
    table_set_rust_fn_static(state, table, "rtrim", trim_right)?;
    Ok(())
}

fn edit_distance(state: &mut LuaState) -> LuaResult<u32> {
    let first = optional_string_bytes(state, 1);
    let second = optional_string_bytes(state, 2);
    let distance = match (first, second) {
        (Some(first), Some(second)) => byte_edit_distance(first, second),
        _ => 0,
    };
    state.push(Val::Num(distance as f64));
    Ok(1)
}

fn optional_string_bytes(state: &LuaState, index: i32) -> Option<&[u8]> {
    let Val::Str(reference) = stack_val(state, index) else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(reference)
        .map(|string| string.data())
}

fn byte_edit_distance(first: &[u8], second: &[u8]) -> usize {
    let mut previous = (0..=second.len()).collect::<Vec<_>>();
    for (row, first_byte) in first.iter().enumerate() {
        let mut current = vec![row + 1; second.len() + 1];
        for (column, second_byte) in second.iter().enumerate() {
            let cost = usize::from(first_byte != second_byte);
            current[column + 1] = (previous[column + 1] + 1)
                .min(current[column] + 1)
                .min(previous[column] + cost);
        }
        previous = current;
    }
    previous[second.len()]
}

fn argument_bytes<'a>(state: &'a LuaState, index: i32, usage: &str) -> LuaResult<Cow<'a, [u8]>> {
    match stack_val(state, index) {
        value @ Val::Num(_) => Ok(Cow::Owned(value.to_string().into_bytes())),
        Val::Str(_) => optional_string_bytes(state, index)
            .map(Cow::Borrowed)
            .ok_or_else(|| runtime_error("string argument has been collected")),
        _ => Err(usage_error(state, index, usage)),
    }
}

fn contains(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local contains = string.contains(str, substring)";
    let str = argument_bytes(state, 1, USAGE)?;
    let substring = argument_bytes(state, 2, USAGE)?;
    let found = contains_bytes(&str, &substring);
    state.push(Val::Bool(found));
    Ok(1)
}

fn starts_with(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local startsWith = string.startswith(str, prefix)";
    let str = argument_bytes(state, 1, USAGE)?;
    let prefix = argument_bytes(state, 2, USAGE)?;
    let found = str.starts_with(&prefix);
    state.push(Val::Bool(found));
    Ok(1)
}

fn ends_with(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local endsWith = string.endswith(str, suffix)";
    let str = argument_bytes(state, 1, USAGE)?;
    let suffix = argument_bytes(state, 2, USAGE)?;
    let found = str.ends_with(&suffix);
    state.push(Val::Bool(found));
    Ok(1)
}

// KMP avoids quadratic rescanning on repeated prefixes, without decoding bytes.
fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.len() > haystack.len() {
        return false;
    }
    let prefixes = matching_prefix_lengths(needle);
    let mut matched = 0;
    for &byte in haystack {
        while matched > 0 && needle[matched] != byte {
            matched = prefixes[matched - 1];
        }
        if needle[matched] == byte {
            matched += 1;
        }
        if matched == needle.len() {
            return true;
        }
    }
    false
}

fn matching_prefix_lengths(needle: &[u8]) -> Vec<usize> {
    let mut prefixes = vec![0; needle.len()];
    let mut matched = 0;
    for index in 1..needle.len() {
        while matched > 0 && needle[matched] != needle[index] {
            matched = prefixes[matched - 1];
        }
        if needle[matched] == needle[index] {
            matched += 1;
        }
        prefixes[index] = matched;
    }
    prefixes
}

enum TrimEdges {
    Left,
    Right,
    Both,
}

fn trim_left(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local trimmed = string.ltrim(str [, characters])";
    trim_bytes(state, TrimEdges::Left, USAGE)
}

fn trim_right(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local trimmed = string.rtrim(str [, characters])";
    trim_bytes(state, TrimEdges::Right, USAGE)
}

fn trim_both(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local trimmed = string.trim(str [, characters])";
    trim_bytes(state, TrimEdges::Both, USAGE)
}

fn trim_bytes(state: &mut LuaState, edges: TrimEdges, usage: &str) -> LuaResult<u32> {
    let bytes = argument_bytes(state, 1, usage)?;
    let characters = if stack_val(state, 2).is_nil() {
        Cow::Borrowed(DEFAULT_TRIM_BYTES)
    } else {
        argument_bytes(state, 2, usage)?
    };
    let retained = strip_edges(&bytes, &characters, edges).to_vec();
    let result = state.gc.intern_string(&retained);
    state.push(Val::Str(result));
    Ok(1)
}

fn strip_edges<'a>(mut bytes: &'a [u8], characters: &[u8], edges: TrimEdges) -> &'a [u8] {
    let mut members = [false; 256];
    for &byte in characters {
        members[usize::from(byte)] = true;
    }
    let outside = |&byte: &u8| !members[usize::from(byte)];
    if matches!(edges, TrimEdges::Left | TrimEdges::Both) {
        let start = bytes.iter().position(outside).unwrap_or(bytes.len());
        bytes = &bytes[start..];
    }
    if matches!(edges, TrimEdges::Right | TrimEdges::Both) {
        let end = bytes.iter().rposition(outside).map_or(0, |index| index + 1);
        bytes = &bytes[..end];
    }
    bytes
}

#[cfg(test)]
mod usage_tests;
