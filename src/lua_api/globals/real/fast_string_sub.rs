//! Fast path for the common `string.sub(text, number, number)` call.
//!
//! Falls back to rilua's native implementation for coercions and errors so
//! the public Lua 5.1 contract (including messages) is unchanged.

use crate::lua_api::WowLuaAppData;
use crate::lua_api::methods::{registry_get, table_get_static};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;
use rilua::{LuaApiMut, LuaResult, Val};

const MAX_BUFFERED_BYTES: usize = 128;
const PREFIX_CACHE_LEN: usize = 32;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let string = table_get_static(state, Val::Table(state.global), "string");
    let Val::Table(string_ref) = string else {
        return Ok(());
    };
    table_set_rust_fn_static(state, string_ref, "sub", fast_string_sub)?;
    let secure = registry_get(state, "__secureenv");
    if let Val::Table(secure_ref) = secure {
        let secure_string = table_get_static(state, Val::Table(secure_ref), "string");
        if let Val::Table(secure_string_ref) = secure_string {
            table_set_rust_fn_static(state, secure_string_ref, "sub", fast_string_sub)?;
        }
    }
    Ok(())
}

fn fast_string_sub(state: &mut LuaState) -> LuaResult<u32> {
    if let Some((source, start, end, source_len)) = fast_sub_args(state) {
        if start == 0 && end == source_len {
            state.push(Val::Str(source));
            return Ok(1);
        }
        if start == 0 && end < PREFIX_CACHE_LEN {
            if let Some(value) = cached_prefix(state, source, end) {
                state.push(Val::Str(value));
                return Ok(1);
            }
        }
        let mut buffer = [0u8; MAX_BUFFERED_BYTES];
        if let Some(len) = copy_sub_range(state, source, start, end, &mut buffer) {
            let value = state.gc.intern_string(&buffer[..len]);
            if start == 0 && end < PREFIX_CACHE_LEN {
                store_prefix(state, source, end, value);
            }
            state.push(Val::Str(value));
            return Ok(1);
        }
    }
    rilua::stdlib::string::str_sub(state)
}

fn fast_sub_args(state: &LuaState) -> Option<(GcRef<LuaString>, usize, usize, usize)> {
    let nargs = state.top.saturating_sub(state.base);
    if nargs < 2 {
        return None;
    }
    let (source, start_raw) = match (stack_val(state, 1), stack_val(state, 2)) {
        (Val::Str(source), Val::Num(start)) => (source, start),
        _ => return None,
    };
    let end_arg = if nargs < 3 || matches!(stack_val(state, 3), Val::Nil) {
        None
    } else {
        match stack_val(state, 3) {
            Val::Num(value) => Some(value),
            _ => return None,
        }
    };
    let len = state.gc.string_arena.get(source)?.data().len() as i64;
    let posrelat = |pos: i64| if pos >= 0 { pos } else { pos + len + 1 };
    let start = posrelat(start_raw as i64).max(1) as usize;
    let end = posrelat(end_arg.map_or(len, |value| value as i64))
        .min(len)
        .max(0) as usize;
    if start <= end {
        Some((source, start - 1, end, len as usize))
    } else {
        Some((source, 0, 0, len as usize))
    }
}

fn copy_sub_range(
    state: &LuaState,
    source: GcRef<LuaString>,
    start: usize,
    end: usize,
    buffer: &mut [u8; MAX_BUFFERED_BYTES],
) -> Option<usize> {
    let data = state.gc.string_arena.get(source)?.data();
    let range = data.get(start..end)?;
    if range.len() > buffer.len() {
        return None;
    }
    buffer[..range.len()].copy_from_slice(range);
    Some(range.len())
}

fn cached_prefix(
    state: &mut LuaState,
    source: GcRef<LuaString>,
    end: usize,
) -> Option<GcRef<LuaString>> {
    let cached = {
        let app = state.app_data_mut::<WowLuaAppData>()?;
        if app.prefix_cache_source != Some(source) {
            app.prefix_cache_source = Some(source);
            app.prefix_cache = [None; PREFIX_CACHE_LEN];
            return None;
        }
        app.prefix_cache[end]?
    };
    state.gc.string_arena.get(cached).map(|_| cached)
}

fn store_prefix(
    state: &mut LuaState,
    source: GcRef<LuaString>,
    end: usize,
    value: GcRef<LuaString>,
) {
    if let Some(app) = state.app_data_mut::<WowLuaAppData>() {
        if app.prefix_cache_source != Some(source) {
            app.prefix_cache_source = Some(source);
            app.prefix_cache = [None; PREFIX_CACHE_LEN];
        }
        app.prefix_cache[end] = Some(value);
    }
}
