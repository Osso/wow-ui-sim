//! rilua RustFn equivalents of globals from utility_api, system_api, and spell_api.
//!
//! Each `pub fn` matches the `RustFn` signature:
//!   `fn(state: &mut LuaState) -> LuaResult<u32>`
//!
//! Arguments are extracted with `stack_val(state, n)` (1-based).
//! Return values are pushed with `state.push(val)` and counted in the return.

mod c_addon_profiler;
mod c_addons;
mod spell_api;
#[cfg(not(feature = "client-wrath"))]
mod table_library;
mod table_util;

#[cfg(not(feature = "client-wrath"))]
pub(crate) use spell_api::guid_unit_token;
pub(crate) use spell_api::{own_cast_is_secret, unit_health_values, usable_power_type};

use crate::lua_api::methods::{call_function_state, call_function_state_multi};
use crate::lua_api::script_helpers::{
    call_error_handler_state, call_reporting_before_unwind, protected_call_state, registry_value,
    report_script_error, root_dispatch_values, set_registry_value, take_error_value,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn};
use rilua::LuaApiMut;
use rilua::table_security::{append_host_text, is_secret_value, wrap_secret};
use rilua::vm::state::{LuaState, MAXCCALLS};
use rilua::{LuaResult, Val, runtime_error};

const BYTE_LOOKUP_SIZE: usize = 256;

// ── Utility API ─────────────────────────────────────────────────────────────

/// wipe(t) — clear all entries from a table and return it.
pub fn wipe(state: &mut LuaState) -> LuaResult<u32> {
    let t = stack_val(state, 1);
    let Val::Table(table_ref) = t else {
        state.push(t);
        return Ok(1);
    };

    wipe_table(state, table_ref)
}

#[cfg(modern_retail_api)]
pub(crate) fn table_wipe(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(table) = stack_val(state, 1) else {
        return Err(rilua::stdlib::type_error(state, 0, "table"));
    };
    wipe_table(state, table)
}

fn wipe_table(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<u32> {
    super::real::table_freeze::ensure_mutable(state, table_ref)?;
    let mut keys = Vec::new();
    if let Some(table) = state.gc.tables.get(table_ref) {
        let mut key = Val::Nil;
        while let Some((next_key, _)) = table.next(key, &state.gc.string_arena)? {
            keys.push(next_key);
            key = next_key;
        }
    }

    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        for key in keys {
            let _ = table.raw_set(key, Val::Nil, &state.gc.string_arena);
        }
    }
    state.gc.barrier_back(table_ref);
    state.push(Val::Table(table_ref));
    Ok(1)
}

/// tinsert(t [, pos], value) — append or insert a value into an array table.
pub fn tinsert(state: &mut LuaState) -> LuaResult<u32> {
    super::real::table_freeze::insert(state)
}

/// tremove(t [, pos]) — remove and return a value from an array table.
pub fn tremove(state: &mut LuaState) -> LuaResult<u32> {
    super::real::table_freeze::remove(state)
}

/// tContains(t, value) — return true if value is present in the table.
///
/// Blizzard's `TableUtil.lua` implementation scans with `pairs(tbl)`, not
/// `ipairs(tbl)`, so hash-only / mixed tables must participate too.
pub fn t_contains(state: &mut LuaState) -> LuaResult<u32> {
    let table = stack_val(state, 1);
    let needle = stack_val(state, 2);
    let found = match table {
        Val::Table(table_ref) => state
            .gc
            .tables
            .get(table_ref)
            .map(|table| table_contains_value(table, needle, state))
            .transpose()?
            .unwrap_or(false),
        _ => false,
    };
    state.push(Val::Bool(found));
    Ok(1)
}

fn table_contains_value(
    table: &rilua::vm::table::Table,
    needle: Val,
    state: &LuaState,
) -> LuaResult<bool> {
    let mut key = Val::Nil;
    while let Some((next_key, value)) = table.next(key, &state.gc.string_arena)? {
        if value == needle {
            return Ok(true);
        }
        key = next_key;
    }
    Ok(false)
}

/// tIndexOf(t, value) — return the integer index of value in t, or nil.
pub fn t_index_of(state: &mut LuaState) -> LuaResult<u32> {
    let table = stack_val(state, 1);
    let needle = stack_val(state, 2);
    let index = match table {
        Val::Table(table_ref) => state.gc.tables.get(table_ref).and_then(|table| {
            table
                .array_slice()
                .iter()
                .position(|value| *value == needle)
                .map(|index| index + 1)
        }),
        _ => None,
    };
    match index {
        Some(index) => state.push(Val::Num(index as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

/// tFilter(t, predicate) — keep only values for which predicate returns true.
pub fn t_filter(state: &mut LuaState) -> LuaResult<u32> {
    let table = stack_val(state, 1);
    let predicate = stack_val(state, 2);
    let Val::Table(table_ref) = table else {
        return Ok(0);
    };
    let Some(table_values) = state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.array_slice().to_vec())
    else {
        return Ok(0);
    };

    let mut kept = Vec::new();
    // The predicate can remove values from the table and collect garbage.
    let saved_top = root_dispatch_values(state, &[], &table_values);
    for value in table_values {
        if matches!(value, Val::Nil) {
            continue;
        }
        let keep = match crate::lua_api::methods::call_function_state(state, predicate, &[value]) {
            Ok(result) => matches!(result, Val::Bool(true)),
            Err(_) => false,
        };
        if keep {
            kept.push(value);
        }
    }
    state.top = saved_top;

    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let len = table.array_slice().len();
        for index in 1..=len {
            let _ = table.raw_set(Val::Num(index as f64), Val::Nil, &state.gc.string_arena);
        }
        for (index, value) in kept.into_iter().enumerate() {
            let _ = table.raw_set(Val::Num((index + 1) as f64), value, &state.gc.string_arena);
        }
    }
    state.gc.barrier_back(table_ref);
    state.push(table);
    Ok(1)
}

pub use table_util::t_invert;
pub use table_util::table_util_find_indexed_mismatch;

/// getglobal(name) — return the global named `name`.
pub fn getglobal(state: &mut LuaState) -> LuaResult<u32> {
    let name_val = stack_val(state, 1);
    let Val::Str(name_ref) = name_val else {
        return Err(runtime_error("getglobal: expected string argument"));
    };
    let name = {
        let lua_str = state
            .gc
            .string_arena
            .get(name_ref)
            .ok_or_else(|| runtime_error("getglobal: invalid string ref"))?;
        String::from_utf8(lua_str.data().to_vec())
            .map_err(|_| runtime_error("getglobal: non-UTF8 name"))?
    };
    let global = state.global;
    let key_ref = state.gc.intern_string(name.as_bytes());
    let val = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key_ref, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    state.push(val);
    Ok(1)
}

/// setglobal(name, value) — set the global named `name` to `value`.
pub fn setglobal(state: &mut LuaState) -> LuaResult<u32> {
    let name_val = stack_val(state, 1);
    let value = stack_val(state, 2);
    let Val::Str(name_ref) = name_val else {
        return Err(runtime_error(
            "setglobal: expected string as first argument",
        ));
    };
    let name = {
        let lua_str = state
            .gc
            .string_arena
            .get(name_ref)
            .ok_or_else(|| runtime_error("setglobal: invalid string ref"))?;
        String::from_utf8(lua_str.data().to_vec())
            .map_err(|_| runtime_error("setglobal: non-UTF8 name"))?
    };
    let global = state.global;
    let key_ref = state.gc.intern_string(name.as_bytes());
    if let Some(t) = state.gc.tables.get_mut(global) {
        let _ = t.raw_set(Val::Str(key_ref), value, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    Ok(0)
}

/// nop(...) — no-operation, discards all arguments.
pub fn nop(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// `strsplit(delimiter, str [, limit])` — split `str` on any character in
/// `delimiter` and push each piece as a separate return value.
pub fn strsplit(state: &mut LuaState) -> LuaResult<u32> {
    let delim = val_to_string_bytes(state, stack_val(state, 1));
    let input = val_to_string_bytes(state, stack_val(state, 2));
    let limit = match stack_val(state, 3) {
        Val::Num(n) if n > 0.0 => Some(n as usize),
        _ => None,
    };
    let (Some(delim), Some(input)) = (delim, input) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let pieces = split_on_delimiter_set(&input, &delim, limit);
    let count = pieces.len() as u32;
    for piece in pieces {
        let s = state.gc.intern_string(&piece);
        state.push(Val::Str(s));
    }
    Ok(count.max(1))
}

/// `strsplittable(delimiter, str [, limit])` — one table holding the
/// `strsplit` pieces. Secure-publication CSV row INFERRED (12.1.5.70688
/// `_G`); no pinned declaration and no Blizzard-cache consumer found.
/// Semantics mirror the base Lua producer `{ strsplit(...) }` exactly,
/// including the nil publish for unconvertible arguments.
pub fn strsplittable(state: &mut LuaState) -> LuaResult<u32> {
    let delim = val_to_string_bytes(state, stack_val(state, 1));
    let input = val_to_string_bytes(state, stack_val(state, 2));
    let limit = match stack_val(state, 3) {
        Val::Num(n) if n > 0.0 => Some(n as usize),
        _ => None,
    };
    let (Some(delim), Some(input)) = (delim, input) else {
        let empty = crate::lua_api::methods::create_table(state);
        state.push(empty);
        return Ok(1);
    };
    let pieces = split_on_delimiter_set(&input, &delim, limit);
    let table = crate::lua_api::methods::create_table(state);
    if let Val::Table(table_ref) = table {
        for (index, piece) in pieces.iter().enumerate() {
            let value = Val::Str(state.gc.intern_string(piece));
            if let Some(entries) = state.gc.tables.get_mut(table_ref) {
                let _ =
                    entries.raw_set(Val::Num(index as f64 + 1.0), value, &state.gc.string_arena);
            }
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(table);
    Ok(1)
}

/// `string.split`, `string.join` and `string.concat`: own closures over the handlers of
/// `strsplit`, `strjoin` and `strconcat`, so the delimiter comes first: `(","):split("a,b")`.
/// VERIFIED for Retail (R88y.y2); the native lists of the other clients have the names.
/// `string.concat` is UNKNOWN for Wrath.
pub(crate) fn register_string_aliases(state: &mut LuaState) -> LuaResult<()> {
    let Val::Table(string) = crate::c_api::global_val(state, "string") else {
        return Err(runtime_error("string library is unavailable"));
    };
    table_set_rust_fn(state, string, "split", strsplit)?;
    table_set_rust_fn(state, string, "join", strjoin)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn(state, string, "concat", super::missing_surface::strconcat)?;
    Ok(())
}

/// `mapvalues(func, ...)`: the first result of `func` for each value.
fn mapvalues(state: &mut LuaState) -> LuaResult<u32> {
    let count = state.top.saturating_sub(state.base);
    let func = stack_val(state, 1);
    if !matches!(func, Val::Function(_)) {
        let got = if count == 0 {
            "no value"
        } else {
            func.type_name()
        };
        return Err(runtime_error(format!(
            "bad argument #1 to '?' (function expected, got {got})"
        )));
    }
    let values = state.stack[state.base..state.top].to_vec();
    // The mapped values stay on the stack, where the garbage collector sees them.
    for &value in values.iter().skip(1) {
        let mapped = call_function_state(state, func, &[value])?;
        state.push(mapped);
    }
    Ok(count.saturating_sub(1) as u32)
}

fn split_on_delimiter_set(input: &[u8], delim: &[u8], limit: Option<usize>) -> Vec<Vec<u8>> {
    let mut delim_lookup = [false; BYTE_LOOKUP_SIZE];
    for &byte in delim {
        delim_lookup[byte as usize] = true;
    }
    let mut pieces = Vec::new();
    let mut current: Vec<u8> = Vec::new();
    let max_pieces = limit.unwrap_or(usize::MAX);
    for &byte in input {
        let is_delim = delim_lookup[byte as usize];
        let can_split = pieces.len() + 1 < max_pieces;
        if is_delim && can_split {
            pieces.push(std::mem::take(&mut current));
        } else {
            current.push(byte);
        }
    }
    pieces.push(current);
    pieces
}

/// `strjoin(delimiter, ...)` — concatenate the variadic arguments separated by
/// `delimiter` with `lua_concat` semantics: strings and numbers only, anything
/// else raises "attempt to concatenate a <type> value" (3.3.5a Script_strjoin;
/// Retail 12.1.5 observation in Meorawr/elune#16).
pub fn strjoin(state: &mut LuaState) -> LuaResult<u32> {
    let delimiter = stack_val(state, 1);
    let mut joined = JoinedText::default();
    for index in state.base + 1..state.top {
        if index > state.base + 1 {
            joined.append_operand(state, delimiter)?;
        }
        joined.append_operand(state, state.stack_get(index))?;
    }
    joined.push(state)
}

/// Text built from strings and numbers. One secret operand makes the whole text
/// secret (patch 12.0.0 API notes: `string.join`, `string.concat`).
#[derive(Default)]
pub(crate) struct JoinedText {
    bytes: Vec<u8>,
    secret: bool,
}

impl JoinedText {
    /// Gives false for a value that is not a string or number, and appends nothing.
    pub(crate) fn append(&mut self, state: &LuaState, value: Val) -> bool {
        self.secret |= is_secret_value(state, value);
        append_host_text(state, value, &mut self.bytes)
    }

    fn append_operand(&mut self, state: &LuaState, value: Val) -> LuaResult<()> {
        if self.append(state, value) {
            return Ok(());
        }
        Err(runtime_error(format!(
            "attempt to concatenate a {} value",
            value.type_name()
        )))
    }

    pub(crate) fn push(self, state: &mut LuaState) -> LuaResult<u32> {
        let text = Val::Str(state.gc.intern_string(&self.bytes));
        let text = if self.secret {
            wrap_secret(state, text)?
        } else {
            text
        };
        state.push(text);
        Ok(1)
    }
}

fn val_to_string_bytes(state: &LuaState, val: Val) -> Option<Vec<u8>> {
    match val {
        Val::Str(s) => state.gc.string_arena.get(s).map(|s| s.data().to_vec()),
        Val::Num(n) => Some(format!("{n}").into_bytes()),
        Val::Bool(b) => Some(if b {
            b"true".to_vec()
        } else {
            b"false".to_vec()
        }),
        _ => None,
    }
}

// ── System API ───────────────────────────────────────────────────────────────

/// type(v) — return the Lua type name of v as a string.
pub fn type_fn(state: &mut LuaState) -> LuaResult<u32> {
    let val = stack_val(state, 1);
    let type_name: &str = match val {
        Val::Nil => "nil",
        Val::Bool(_) => "boolean",
        Val::Num(_) => "number",
        Val::Str(_) => "string",
        Val::Table(_) => "table",
        Val::Function(_) => "function",
        Val::Userdata(_) | Val::LightUserdata(_) | Val::Thread(_) => "userdata",
    };
    let s = state.gc.intern_string_static(type_name.as_bytes());
    state.push(Val::Str(s));
    Ok(1)
}

/// GetBuildOption(name) — return the value of a named client build option.
pub fn get_build_option(state: &mut LuaState) -> LuaResult<u32> {
    let is_restricted_aura_api = matches!(
        stack_val(state, 1),
        Val::Str(name)
            if state
                .gc
                .string_arena
                .get(name)
                .is_some_and(|name| name.data() == b"RestrictedAuraAPI")
    ) && cfg!(feature = "retail-12-1-0");

    state.push(if is_restricted_aura_api {
        Val::Bool(true)
    } else {
        Val::Nil
    });
    Ok(1)
}

/// IsPublicTestClient() — true on PTR only, with IsBetaBuild false and IsPublicBuild true.
/// VERIFIED on PTR 12.1.7.70668 and Mists 5.5.4 (clean room 104 and 162), INFERRED on the others.
pub fn is_public_test_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(
        crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr,
    ));
    Ok(1)
}

/// IsBetaBuild() — always false in the simulator.
pub fn is_beta_build(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// IsPublicBuild() — always true in the simulator.
pub fn is_public_build(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// INFERRED R88fi: BNFeaturesEnabled follows the supplied connection mode.
pub fn bn_features_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = player_bnet_features_enabled(state)?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

/// INFERRED R88fi: connected aliases the features-enabled connection predicate.
pub fn bn_features_enabled_and_connected(state: &mut LuaState) -> LuaResult<u32> {
    let connected = player_bnet_connected(state)?;
    state.push(Val::Bool(connected));
    Ok(1)
}

fn player_bnet_features_enabled(state: &mut LuaState) -> LuaResult<bool> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    {
        return Ok(crate::lua_api::methods::borrow_state(state)?
            .bnet_connection
            .features_enabled);
    }
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    {
        let _ = state;
        Ok(false)
    }
}

fn player_bnet_connected(state: &mut LuaState) -> LuaResult<bool> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    {
        let connection = crate::lua_api::methods::borrow_state(state)?.bnet_connection;
        return Ok(connection.features_enabled && connection.connected);
    }
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    {
        let _ = state;
        Ok(false)
    }
}

/// INFERRED R88fi: BNConnected aliases BNFeaturesEnabledAndConnected on Retail/Forever/Wrath.
pub fn bn_connected(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let connected = player_bnet_connected(state)?;
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    let connected = {
        let _ = state;
        true
    };
    state.push(Val::Bool(connected));
    Ok(1)
}

/// IsGMClient() — always false.
pub fn is_gm_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// RegisterStaticConstants(t) — no-op stub.
pub fn register_static_constants(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// pcall(f, ...) — protected call.
pub fn pcall(state: &mut LuaState) -> LuaResult<u32> {
    let func = stack_val(state, 1);
    let args: Vec<Val> = ((state.base + 1)..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    match protected_call_state(state, func, &args) {
        Ok(results) => {
            state.push(Val::Bool(true));
            for result in &results {
                state.push(*result);
            }
            Ok(1 + results.len() as u32)
        }
        Err(error) => {
            state.push(Val::Bool(false));
            state.push(error);
            Ok(2)
        }
    }
}

/// xpcall(f, handler, ...). VERIFIED (clean-room answer 408, Retail, PTR, Forever and Mists):
/// one frame between caller and `f`; all further arguments go to `f`; the handler runs
/// before the unwind, without the client wrapper of the global handler.
pub fn xpcall(state: &mut LuaState) -> LuaResult<u32> {
    if state.top - state.base < 2 {
        return Err(runtime_error(
            "bad argument #2 to 'xpcall' (value expected)",
        ));
    }
    let func = stack_val(state, 1);
    let handler = stack_val(state, 2);
    let args: Vec<Val> = ((state.base + 2)..state.top)
        .map(|index| state.stack_get(index))
        .collect();
    let mut handled = None;
    state.push(Val::Bool(true));
    let count = call_reporting_before_unwind(state, func, &args, |state, error| {
        handled = Some(run_xpcall_handler(state, handler, error));
    });
    let Some(value) = handled else {
        return Ok(1 + count);
    };
    state.push(Val::Bool(false));
    state.push(value);
    Ok(2)
}

/// The handler stays active while it runs, so it gets its own errors too, each one call
/// level deeper, until the VM ends it at its hard limit (answer 408, VERIFIED). The error
/// value is then "error in error handling", also for a handler that is no function (INFERRED).
fn run_xpcall_handler(state: &mut LuaState, handler: Val, mut error: Val) -> Val {
    const DEPTH_LIMIT: u16 = MAXCCALLS + MAXCCALLS / 8;
    while matches!(handler, Val::Function(_)) && state.call_depth + 1 < DEPTH_LIMIT {
        let base = state.top;
        state.ensure_stack(base + 2);
        state.stack_set(base, handler);
        state.stack_set(base + 1, error);
        state.top = base + 2;
        state.error_object = None;
        match state.call_function(base, 1) {
            Ok(()) => return state.stack_get(base),
            Err(err) => error = take_error_value(state, &err),
        }
        state.call_depth += 1;
    }
    Val::Str(state.gc.intern_string_static(b"error in error handling"))
}

/// securecall(name_or_func, ...) — call a function, or a global by name, with
/// the caller taint cleared (simulator policy, AGENTS.md "Taint System").
pub fn securecall(state: &mut LuaState) -> LuaResult<u32> {
    let target = stack_val(state, 1);
    let func = resolve_securecall_function(state);

    if !matches!(func, Val::Function(_)) {
        let message = if matches!(target, Val::Str(_) | Val::Num(_)) {
            // Named targets report the securecall function-type error.
            "securecall: function expected"
        } else {
            "attempt to call a nil value"
        };
        call_error_handler_state(state, message);
        return Ok(0);
    }

    let args = collect_securecall_args(state);
    Ok(call_with_secure_taint(state, func, &args))
}

/// securecallfunction(func, ...). Clients with secret values keep the caller
/// taint (WM61 S2); the others clear it, as securecall does.
pub fn securecallfunction(state: &mut LuaState) -> LuaResult<u32> {
    let func = stack_val(state, 1);
    if state.base >= state.top || func == Val::Nil {
        call_error_handler_state(state, "attempt to call a nil value");
        return Ok(0);
    }

    let args = collect_securecall_args(state);
    if crate::client_profile::ACTIVE.uses_secret_values() {
        Ok(call_and_report(state, func, &args))
    } else {
        Ok(call_with_secure_taint(state, func, &args))
    }
}

fn resolve_securecall_function(state: &mut LuaState) -> Val {
    let name = match stack_val(state, 1) {
        Val::Str(name) => name,
        Val::Num(number) => state.gc.intern_string(number.to_string().as_bytes()),
        value => return value,
    };
    state
        .gc
        .tables
        .get(state.global)
        .map(|table| table.get_str(name, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn collect_securecall_args(state: &LuaState) -> Vec<Val> {
    let arg_count = (state.top - state.base).saturating_sub(1);
    (0..arg_count)
        .map(|index| state.stack_get(state.base + 1 + index))
        .collect()
}

pub(crate) fn call_with_secure_taint(state: &mut LuaState, func: Val, args: &[Val]) -> u32 {
    let saved_taints = clear_securecall_taint(state);
    let count = call_and_report(state, func, args);
    restore_securecall_taint(state, saved_taints);
    count
}

/// Request 97 Q2: the error handler runs before the unwind, the caller
/// continues, and a failed call returns nothing. The results are left on the
/// stack; their number is returned.
fn call_and_report(state: &mut LuaState, func: Val, args: &[Val]) -> u32 {
    call_reporting_before_unwind(state, func, args, report_script_error)
}

fn clear_securecall_taint(state: &mut LuaState) -> Vec<Option<String>> {
    let active_depth = state.ci.saturating_add(1);
    let mut saved_taints = Vec::with_capacity(active_depth);
    for call_info in state.call_stack.iter_mut().take(active_depth) {
        saved_taints.push(call_info.taint.clone());
        call_info.taint = None;
    }
    saved_taints
}

fn restore_securecall_taint(state: &mut LuaState, saved_taints: Vec<Option<String>>) {
    for (call_info, taint) in state.call_stack.iter_mut().zip(saved_taints) {
        call_info.taint = taint;
    }
}

const ERROR_HANDLER_KEY: &str = "__error_handler";

const ASSERTSAFE_DEFAULT_MESSAGE: &str = "non-fatal assertion failed";
const ASSERTSAFE_PREFIX: &str = "assertsafe: ";

/// `assertsafe(cond, message)` — non-throwing assertion.
///
/// When `cond` is falsy, format the message and report it through the same
/// pipeline that records raised errors (`lua_error_records` + the active
/// error handler). When `cond` is truthy, this is a no-op. Either way the
/// function returns `cond` so callers can chain it like `assert`.
///
/// The reported message is prefixed with `"assertsafe: "` so it stays
/// distinguishable from real raised errors in `lua-errors` JSON output.
pub fn assertsafe(state: &mut LuaState) -> LuaResult<u32> {
    let cond = stack_val(state, 1);
    let is_truthy = !matches!(cond, Val::Nil | Val::Bool(false));
    if is_truthy {
        state.push(cond);
        return Ok(1);
    }
    let raw_message = stack_val(state, 2);
    let formatted = format_assertsafe_message(state, raw_message);
    let prefixed = format!("{ASSERTSAFE_PREFIX}{formatted}");
    call_error_handler_state(state, &prefixed);
    state.push(cond);
    Ok(1)
}

fn format_assertsafe_message(state: &mut LuaState, raw_message: Val) -> String {
    if let Val::Function(_) = raw_message {
        return invoke_message_callback(state, raw_message);
    }
    if matches!(raw_message, Val::Nil) {
        return ASSERTSAFE_DEFAULT_MESSAGE.to_string();
    }
    val_to_string_or_default(state, raw_message)
}

fn invoke_message_callback(state: &mut LuaState, callback: Val) -> String {
    let Ok(results) = call_function_state_multi(state, callback, &[]) else {
        return ASSERTSAFE_DEFAULT_MESSAGE.to_string();
    };
    let Some(first) = results.into_iter().next() else {
        return ASSERTSAFE_DEFAULT_MESSAGE.to_string();
    };
    val_to_string_or_default(state, first)
}

fn val_to_string_or_default(state: &LuaState, val: Val) -> String {
    val_to_string_bytes(state, val)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_else(|| ASSERTSAFE_DEFAULT_MESSAGE.to_string())
}

pub fn seterrorhandler(state: &mut LuaState) -> LuaResult<u32> {
    let handler = stack_val(state, 1);
    if !matches!(handler, Val::Function(_)) {
        return Err(runtime_error("Usage: seterrorhandler(errfunc)"));
    }
    set_registry_value(state, ERROR_HANDLER_KEY, handler);
    Ok(0)
}

pub fn geterrorhandler(state: &mut LuaState) -> LuaResult<u32> {
    let handler = ensure_error_handler(state)?;
    state.push(handler);
    Ok(1)
}

fn ensure_error_handler(state: &mut LuaState) -> LuaResult<Val> {
    let existing = registry_value(state, ERROR_HANDLER_KEY);
    if existing != Val::Nil {
        return Ok(existing);
    }
    let default_handler = build_default_error_handler(state)?;
    set_registry_value(state, ERROR_HANDLER_KEY, default_handler);
    Ok(default_handler)
}

fn build_default_error_handler(state: &mut LuaState) -> LuaResult<Val> {
    let func = state.load("return function(_msg) end")?;
    let call_base = state.top;
    state.ensure_stack(call_base + 2);
    state.stack_set(call_base, Val::Function(func.gc_ref()));
    state.top = call_base + 1;
    state.call_function(call_base, 1)?;
    let result = state.stack_get(call_base);
    state.top = call_base;
    Ok(result)
}

// ── Registration ─────────────────────────────────────────────────────────────

/// Register all functions in this module as rilua globals.
///
/// Call this once after the rilua `Lua` instance is created.
pub fn register_all(lua: &mut rilua::Lua) -> rilua::LuaResult<()> {
    register_utility_globals(lua)?;
    register_system_globals(lua)?;
    spell_api::register_spell_globals(lua)?;
    crate::lua_api::globals::real::timerunning::register_all(lua)?;

    let state = lua.state_mut();
    register_system_tables(state)?;
    crate::c_api::register_utility_bootstrap_tables(state)?;
    c_addons::register_legacy_addon_globals(state)?;
    crate::lua_api::globals::real::container_legacy::register_legacy_container_globals(state)?;
    crate::lua_api::globals::real::item_legacy::register_legacy_item_globals(state)?;
    crate::lua_api::globals::real::spell_flyout_legacy::register_legacy_spell_flyout_globals(
        state,
    )?;
    crate::lua_api::globals::real::specialization_legacy::register_legacy_specialization_globals(
        state,
    )?;
    crate::lua_api::globals::real::loot_specialization::register(state)?;
    if crate::client_profile::ACTIVE.has_global_spell_intro() {
        crate::lua_api::globals::real::spell_intro::register(state)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    crate::lua_api::globals::real::set_role_button::register(state)?;
    #[cfg(feature = "cinematic-summary")]
    crate::lua_api::globals::real::cinematic_summary::register(state)?;
    crate::lua_api::globals::real::ui_widget_container::register_widget_container_mixin(state)?;

    Ok(())
}

fn register_system_tables(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    table_library::register(state)?;
    table_util::register_table_util(state)?;
    c_addons::register_c_addons(state)?;
    c_addon_profiler::register_c_addon_profiler(state)?;
    Ok(())
}

pub(crate) fn register_secure_environment_base_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "strsplit", strsplit)?;
    LuaApiMut::register_function(lua, "strjoin", strjoin)?;
    register_secure_calls(lua)
}

/// Replaces rilua's `securecall` and its `securecallfunction` alias, which
/// propagate errors.
fn register_secure_calls(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "securecall", securecall)?;
    LuaApiMut::register_function(lua, "securecallfunction", securecallfunction)
}

fn register_utility_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "wipe", wipe)?;
    LuaApiMut::register_function(lua, "tinsert", tinsert)?;
    LuaApiMut::register_function(lua, "tremove", tremove)?;
    LuaApiMut::register_function(lua, "tContains", t_contains)?;
    LuaApiMut::register_function(lua, "tIndexOf", t_index_of)?;
    LuaApiMut::register_function(lua, "tFilter", t_filter)?;
    LuaApiMut::register_function(lua, "tInvert", t_invert)?;
    LuaApiMut::register_function(lua, "getglobal", getglobal)?;
    LuaApiMut::register_function(lua, "setglobal", setglobal)?;
    LuaApiMut::register_function(lua, "nop", nop)?;
    LuaApiMut::register_function(lua, "strsplittable", strsplittable)?;
    LuaApiMut::register_function(lua, "mapvalues", mapvalues)?;
    if !crate::client_profile::is_active_retail_12_1_5() {
        LuaApiMut::register_function(lua, "strsplit", strsplit)?;
        LuaApiMut::register_function(lua, "strjoin", strjoin)?;
    }
    Ok(())
}

fn register_system_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "type", type_fn)?;
    LuaApiMut::register_function(lua, "GetBuildOption", get_build_option)?;
    LuaApiMut::register_function(lua, "IsPublicTestClient", is_public_test_client)?;
    LuaApiMut::register_function(lua, "IsBetaBuild", is_beta_build)?;
    LuaApiMut::register_function(lua, "IsPublicBuild", is_public_build)?;
    LuaApiMut::register_function(lua, "BNFeaturesEnabled", bn_features_enabled)?;
    LuaApiMut::register_function(
        lua,
        "BNFeaturesEnabledAndConnected",
        bn_features_enabled_and_connected,
    )?;
    LuaApiMut::register_function(lua, "BNConnected", bn_connected)?;
    LuaApiMut::register_function(lua, "IsGMClient", is_gm_client)?;
    LuaApiMut::register_function(lua, "RegisterStaticConstants", register_static_constants)?;
    LuaApiMut::register_function(lua, "pcall", pcall)?;
    LuaApiMut::register_function(lua, "xpcall", xpcall)?;
    register_secure_calls(lua)?;
    LuaApiMut::register_function(lua, "seterrorhandler", seterrorhandler)?;
    // VERIFIED (BASELINE-39): the name is in the secure base. UNKNOWN (R88k.7): flags are unproved. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    crate::lua_api::globals::security::register_unknown_allowlist_function(
        lua,
        "geterrorhandler",
        geterrorhandler,
    )?;
    LuaApiMut::register_function(lua, "assertsafe", assertsafe)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApi, LuaApiMut};

    #[test]
    fn secure_taint_call_does_not_retry_matching_lua_error_text() {
        let mut lua = rilua::Lua::new().expect("lua should initialize");
        lua.exec("__secure_error_calls = 0")
            .expect("counter should initialize");
        let loader = lua
            .state_mut()
            .load(
                r#"
                    return function()
                        __secure_error_calls = __secure_error_calls + 1
                        error("expected Lua closure in execute: genuine secure failure")
                    end
                "#,
            )
            .expect("failing function source should compile");
        let failing =
            call_function_state_multi(lua.state_mut(), Val::Function(loader.gc_ref()), &[])
                .expect("failing function should load")[0];
        lua.state_mut().call_stack[0].taint = Some("SecureProbe".to_string());

        let count = call_with_secure_taint(lua.state_mut(), failing, &[]);
        assert_eq!(count, 0, "a failed secure call returns nothing");
        assert_eq!(
            lua.state().call_stack[0].taint.as_deref(),
            Some("SecureProbe"),
            "securecall must restore caller taint"
        );

        let counter_loader = lua
            .state_mut()
            .load("return __secure_error_calls")
            .expect("counter source should compile");
        let calls =
            call_function_state_multi(lua.state_mut(), Val::Function(counter_loader.gc_ref()), &[])
                .expect("subsequent direct call should succeed");
        assert_eq!(calls, vec![Val::Num(1.0)], "failing function must run once");
    }

    #[test]
    fn type_global_returns_wow_type_names() {
        let env = WowLuaEnv::new().expect("fresh Lua env");
        let result: (String, String, String, String, String) = env
            .eval("return type('x'), type({}), type(function() end), type(1), type(nil)")
            .expect("type results");

        assert_eq!(
            result,
            (
                "string".to_string(),
                "table".to_string(),
                "function".to_string(),
                "number".to_string(),
                "nil".to_string(),
            )
        );
    }

    #[test]
    fn strjoin_concatenates_like_lua_concat() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let result: String = env
            .eval(
                r#"
                local joined = strjoin(",", "a", 1.5, "b")
                local ok_nil, err_nil = pcall(strjoin, ",", "a", nil)
                local ok_bool, err_bool = pcall(strjoin, ",", "a", true)
                return joined .. "|" .. strjoin(",") .. "|" .. strjoin(nil, "solo")
                    .. "|" .. tostring(ok_nil) .. ":" .. tostring(err_nil)
                    .. "|" .. tostring(ok_bool) .. ":" .. tostring(err_bool)
                "#,
            )
            .expect("strjoin probe should run");
        assert_eq!(
            result,
            "a,1.5,b||solo|false:attempt to concatenate a nil value\
             |false:attempt to concatenate a boolean value"
        );
    }
}
