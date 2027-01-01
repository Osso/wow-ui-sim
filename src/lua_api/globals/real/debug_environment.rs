//! Runtime debug queries backed by rilua call state.

use crate::lua_api::methods::table_get;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::{display_text, protected_call_state};
use crate::lua_api::taint::{MACRO_TAINT, keep_frame_taint};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaError, LuaResult, RuntimeError, Val};

/// Clean-room answer 408: the heights and `debuglocals` are VERIFIED on Retail, PTR, Forever and Mists, and
/// INFERRED on Era and Anniversary.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "GetSourceLocation", get_source_location)?;
    LuaApiMut::register_function(lua, "debuglocals", super::debug_locals::debuglocals)?;
    LuaApiMut::register_function(lua, "GetCallstackHeight", get_callstack_height)?;
    LuaApiMut::register_function(lua, "GetErrorCallstackHeight", read_error_callstack_height)?;
    LuaApiMut::register_function(lua, "SetErrorCallstackHeight", set_error_callstack_height)
}

/// `RunScript(text)` — compile and execute `text` in the global
/// environment, discarding every result (no declared returns,
/// `FrameScriptDocumentation.lua:364`, Retail+Forever).
///
/// VERIFIED consumer: the `/script` slash handler in
/// `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` discards results.
/// INFERRED (base Lua contract preserved): non-string input publishes
/// nil; syntax and runtime errors raise with their original error
/// value. Native error publication is UNKNOWN. Compilation always goes
/// through the global `loadstring` wrapper, so BOM stripping and taint
/// stamping match `loadstring` in every startup phase, including after
/// `EnvironmentCleanup.lua` clears `loadstring_untainted`. The text that secure code runs, as
/// `/run` in the chat or a macro, has the source of a macro (INFERRED from clean-room answer 432).
/// INFERRED: the source does not stay with the caller, so the chat code after `/run` is secure.
pub(crate) fn register_run_script(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "RunScript", run_script)
}

fn run_script(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Str(source_ref) = stack_val(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let loader = loadstring_global(state);
    let chunk = compile_chunk(state, loader, Val::Str(source_ref))?;
    if let Val::Function(function) = chunk
        && rilua::api::state_is_secure(state)
    {
        rilua::stdlib::taint::set_closure_taint(state, function, Some(MACRO_TAINT))?;
    }
    keep_frame_taint(state, |state| execute_chunk(state, chunk))?;
    Ok(0)
}

fn loadstring_global(state: &mut LuaState) -> Val {
    table_get(state, Val::Table(state.global), "loadstring")
}

fn compile_chunk(state: &mut LuaState, loader: Val, source: Val) -> LuaResult<Val> {
    let mut results = call_preserving_error(state, loader, &[source])?.into_iter();
    match results.next() {
        Some(chunk @ Val::Function(_)) => Ok(chunk),
        // `loadstring` reports failure as `(nil, diagnostic)`; the
        // diagnostic is the error value, not the nil chunk.
        Some(_) => Err(error_from_value(state, results.next().unwrap_or(Val::Nil))),
        None => Err(error_from_value(state, Val::Nil)),
    }
}

fn execute_chunk(state: &mut LuaState, chunk: Val) -> LuaResult<()> {
    call_preserving_error(state, chunk, &[])?;
    Ok(())
}

/// Call `func` without an `xpcall` handler: the runner's error value
/// is restored onto `state.error_object` so an outer `pcall` observes
/// the original value (tables included), and the returned
/// `RuntimeError` message is that value's display string.
fn call_preserving_error(state: &mut LuaState, func: Val, args: &[Val]) -> LuaResult<Vec<Val>> {
    match protected_call_state(state, func, args) {
        Ok(results) => Ok(results),
        Err(error_value) => Err(error_from_value(state, error_value)),
    }
}

fn error_from_value(state: &mut LuaState, error_value: Val) -> LuaError {
    state.error_object = Some(error_value);
    LuaError::Runtime(RuntimeError::new(display_text(state, error_value)))
}

#[cfg(not(feature = "client-wrath"))]
fn get_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    // The base frame and this function do not count (clean-room answer 30).
    state.push(Val::Num(state.ci.saturating_sub(1) as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_source_location(state: &mut LuaState) -> LuaResult<u32> {
    // Native level two lies under a protected callback that is folded into this
    // function: it is the direct caller (clean-room answer 28). No frame, no result.
    let Some(frame) = state.call_stack[..state.ci].last() else {
        return Ok(0);
    };
    let Val::Function(function) = state.stack_get(frame.func) else {
        return Ok(0);
    };
    let location = match state.gc.closures.get(function) {
        Some(rilua::vm::closure::Closure::Lua(closure)) => {
            let proto = &closure.proto;
            let line = proto.line_info.get(frame.saved_pc.saturating_sub(1));
            let line = line.map_or(-1, |&n| i64::from(n));
            format!("{}:{line}", proto.source)
        }
        Some(_) => "=[C]:-1".to_owned(),
        None => return Ok(0),
    };
    let result = state.gc.intern_string(location.as_bytes());
    state.push(Val::Str(result));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn read_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = borrow_state(state)?.error_callstack_height;
    state.push(height.map_or(Val::Nil, Val::Num));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn set_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = Option::<f64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.error_callstack_height = height;
    Ok(0)
}
