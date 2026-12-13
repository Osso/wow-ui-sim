//! Runtime debug queries backed by rilua call state.

use crate::lua_api::methods::table_get;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::protected_lua_pcall_state;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetCallstackHeight", get_callstack_height)?;
    // Retail and Forever FrameScriptDocumentation.lua:189–195, 480–487.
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
/// nil; syntax and runtime errors raise. Native error publication is
/// UNKNOWN. Compilation goes through the untainted `loadstring`
/// original so the chunk's taint follows the caller, matching
/// `loadstring` semantics instead of stamping here.
pub(crate) fn register_run_script(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "RunScript", run_script)
}

fn run_script(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Str(source_ref) = stack_val(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let loader = loadstring_global(state);
    let compiled = protected_lua_pcall_state(state, loader, &[Val::Str(source_ref)])
        .map_err(|error| runtime_error(format!("RunScript: {error}")))?;
    let chunk = match compiled.into_iter().next() {
        Some(Val::Function(chunk)) => chunk,
        Some(other) => {
            return Err(runtime_error(format!(
                "RunScript: loadstring returned {}",
                other.type_name()
            )));
        }
        None => return Err(runtime_error("RunScript: empty chunk")),
    };
    protected_lua_pcall_state(state, Val::Function(chunk), &[])
        .map_err(|error| runtime_error(error))?;
    Ok(0)
}

fn loadstring_global(state: &mut LuaState) -> Val {
    let untainted = table_get(state, Val::Table(state.global), "loadstring_untainted");
    if matches!(untainted, Val::Function(_)) {
        return untainted;
    }
    table_get(state, Val::Table(state.global), "loadstring")
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn get_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(state.ci as f64));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = borrow_state(state)?.error_callstack_height;
    state.push(height.map_or(Val::Nil, Val::Num));
    Ok(1)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn set_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = Option::<f64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.error_callstack_height = height;
    Ok(0)
}
