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

enum FastSub {
    Full(GcRef<LuaString>),
    Cached(GcRef<LuaString>),
    Slice(GcRef<LuaString>, usize, usize),
    Fallback,
}

fn fast_string_sub(state: &mut LuaState) -> LuaResult<u32> {
    let mut buffer = [0u8; MAX_BUFFERED_BYTES];
    match prepare_fast_sub(state, &mut buffer) {
        FastSub::Full(source) => state.push(Val::Str(source)),
        FastSub::Cached(value) => state.push(Val::Str(value)),
        FastSub::Slice(source, end, len) => {
            let value = state.gc.intern_string(&buffer[..len]);
            store_prefix(state, source, end, value);
            state.push(Val::Str(value));
        }
        FastSub::Fallback => return rilua::stdlib::string::str_sub(state),
    }
    Ok(1)
}

fn prepare_fast_sub(state: &LuaState, buffer: &mut [u8; MAX_BUFFERED_BYTES]) -> FastSub {
    let Some((source, start, end)) = fast_sub_bounds(state) else {
        return FastSub::Fallback;
    };
    let Some(data) = state.gc.string_arena.get(source).map(|s| s.data()) else {
        return FastSub::Fallback;
    };
    if start == 0 && end == data.len() {
        return FastSub::Full(source);
    }
    if start == 0 && end < PREFIX_CACHE_LEN {
        if let Some(value) = cached_prefix(state, source, end) {
            return FastSub::Cached(value);
        }
    }
    let range = &data[start..end];
    if range.len() > buffer.len() {
        return FastSub::Fallback;
    }
    buffer[..range.len()].copy_from_slice(range);
    FastSub::Slice(source, end, range.len())
}

fn fast_sub_bounds(state: &LuaState) -> Option<(GcRef<LuaString>, usize, usize)> {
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
        Some((source, start - 1, end))
    } else {
        Some((source, 0, 0))
    }
}

fn cached_prefix(
    state: &LuaState,
    source: GcRef<LuaString>,
    end: usize,
) -> Option<GcRef<LuaString>> {
    let (cached_source, value) = state
        .app_data::<WowLuaAppData>()?
        .prefix_cache
        .get(end)?
        .as_ref()?;
    if *cached_source != source {
        return None;
    }
    state.gc.string_arena.get(*value).map(|_| *value)
}

fn store_prefix(
    state: &mut LuaState,
    source: GcRef<LuaString>,
    end: usize,
    value: GcRef<LuaString>,
) {
    if let Some(app) = state.app_data_mut::<WowLuaAppData>() {
        if let Some(slot) = app.prefix_cache.get_mut(end) {
            *slot = Some((source, value));
        }
    }
}
