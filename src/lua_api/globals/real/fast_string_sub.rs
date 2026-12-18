//! Fast path for the common `string.sub(text, number, number)` call.
//!
//! Falls back to rilua's native implementation for coercions and errors so
//! the public Lua 5.1 contract (including messages) is unchanged.

use crate::lua_api::methods::{registry_get, table_get_static};
use crate::lua_bridge::table_set_leaf_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let string = table_get_static(state, Val::Table(state.global), "string");
    let Val::Table(string_ref) = string else {
        return Ok(());
    };
    table_set_leaf_rust_fn_static(state, string_ref, "sub", fast_string_sub)?;
    let secure = registry_get(state, "__secureenv");
    if let Val::Table(secure_ref) = secure {
        let secure_string = table_get_static(state, Val::Table(secure_ref), "string");
        if let Val::Table(secure_string_ref) = secure_string {
            table_set_leaf_rust_fn_static(state, secure_string_ref, "sub", fast_string_sub)?;
        }
    }
    Ok(())
}

fn fast_string_sub(state: &mut LuaState) -> LuaResult<u32> {
    let Some((source, start, end, len)) = fast_sub_bounds(state) else {
        return fast_sub_fallback(state);
    };
    let result = if start == 0 && end == len {
        Some(source)
    } else {
        state.gc.intern_string_subslice(source, start, end)
    };
    let Some(result) = result else {
        return fast_sub_fallback(state);
    };
    let value = Val::Str(result);
    if state.in_leaf_call() {
        state.leaf_result(0, value);
    } else {
        state.push(value);
    }
    Ok(1)
}

fn fast_sub_fallback(state: &mut LuaState) -> LuaResult<u32> {
    if state.in_leaf_call() {
        return Ok(rilua::LEAF_FALLBACK_RESULT);
    }
    rilua::stdlib::string::str_sub(state)
}

#[inline]
fn fast_sub_bounds(state: &LuaState) -> Option<(GcRef<LuaString>, usize, usize, usize)> {
    let base = state.base;
    let nargs = state.top.saturating_sub(base);
    if nargs < 2 {
        return None;
    }
    let (source, start_raw) = match (state.stack[base], state.stack[base + 1]) {
        (Val::Str(source), Val::Num(start)) => (source, start),
        _ => return None,
    };
    let end_arg = if nargs < 3 || matches!(state.stack[base + 2], Val::Nil) {
        None
    } else {
        match state.stack[base + 2] {
            Val::Num(value) => Some(value),
            _ => return None,
        }
    };
    let len = state.gc.string_arena.get(source)?.data().len() as i64;
    let (start, end) = fast_sub_range(len, start_raw, end_arg);
    if start <= end {
        Some((source, start - 1, end, len as usize))
    } else {
        Some((source, 0, 0, len as usize))
    }
}

#[inline]
fn fast_sub_range(len: i64, start_raw: f64, end_arg: Option<f64>) -> (usize, usize) {
    if start_raw == 1.0 {
        if let Some(end) = end_arg {
            if end.is_finite() && end >= 0.0 {
                return (1, (end as i64).min(len).max(0) as usize);
            }
        } else {
            return (1, len as usize);
        }
    }
    positive_sub_range(len, start_raw, end_arg)
        .unwrap_or_else(|| relative_sub_range(len, start_raw, end_arg))
}

#[inline]
fn relative_sub_range(len: i64, start_raw: f64, end_arg: Option<f64>) -> (usize, usize) {
    let posrelat = |pos: i64| if pos >= 0 { pos } else { pos + len + 1 };
    let start = posrelat(start_raw as i64).max(1) as usize;
    let end = posrelat(end_arg.map_or(len, |value| value as i64))
        .min(len)
        .max(0) as usize;
    (start, end)
}

#[inline]
fn positive_sub_range(len: i64, start_raw: f64, end_arg: Option<f64>) -> Option<(usize, usize)> {
    if !start_raw.is_finite() || start_raw < 1.0 {
        return None;
    }
    let end = match end_arg {
        None => len,
        Some(value) if value.is_finite() && value >= 0.0 => value as i64,
        _ => return None,
    };
    if end > len {
        return None;
    }
    Some((start_raw as i64 as usize, end as usize))
}
