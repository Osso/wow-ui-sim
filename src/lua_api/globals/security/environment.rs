//! Real secure/global environment helpers exposed by the WoW client.

use rilua::{
    LuaApiMut, LuaError, LuaResult, RuntimeError, Val, vm::closure::Closure, vm::state::LuaState,
};

use super::hook_forbidden::setsecurehookforbidden;
use super::pcall_with_env::pcallwithenv;
use crate::lua_api::taint::is_active_stack_tainted;

pub(crate) fn register_environment_helpers(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "IsInGlobalEnvironment", is_in_global_environment)?;
    LuaApiMut::register_function(lua, "GetGlobalEnvironment", get_global_environment)?;
    LuaApiMut::register_function(lua, "GetCurrentEnvironment", get_current_environment)?;
    LuaApiMut::register_function(lua, "SwapToGlobalEnvironment", swap_to_global_environment)?;
    // 3.3.5a predates both. The secure environment copies only the first (answer 374).
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "pcallwithenv", pcallwithenv)?;
        LuaApiMut::register_function(lua, "setsecurehookforbidden", setsecurehookforbidden)?;
    }
    Ok(())
}

fn is_in_global_environment(state: &mut LuaState) -> LuaResult<u32> {
    // A Rust primitive observes the caller before Lua tail-call frame replacement.
    let caller_environment = state.call_stack[..=state.ci]
        .iter()
        .rev()
        .find_map(|frame| {
            let Val::Function(function) = state.stack_get(frame.func) else {
                return None;
            };
            match state.gc.closures.get(function) {
                Some(Closure::Lua(closure)) => Some(closure.env),
                _ => None,
            }
        });
    state.push(Val::Bool(caller_environment == Some(state.global)));
    Ok(1)
}

fn get_global_environment(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Table(state.global));
    Ok(1)
}

fn caller_function(state: &LuaState) -> Option<Val> {
    state.call_stack[..state.ci].iter().rev().find_map(|frame| {
        let value = state.stack_get(frame.func);
        matches!(value, Val::Function(_)).then_some(value)
    })
}

fn caller_environment(state: &LuaState) -> rilua::vm::gc::arena::GcRef<rilua::vm::table::Table> {
    caller_function(state)
        .and_then(|value| match value {
            Val::Function(function) => {
                state
                    .gc
                    .closures
                    .get(function)
                    .map(|closure| match closure {
                        Closure::Lua(closure) => closure.env,
                        Closure::Rust(_) => state.global,
                    })
            }
            _ => None,
        })
        .unwrap_or(state.global)
}

fn get_current_environment(state: &mut LuaState) -> LuaResult<u32> {
    let environment = caller_environment(state);
    state.push(Val::Table(environment));
    Ok(1)
}

fn swap_to_global_environment(state: &mut LuaState) -> LuaResult<u32> {
    if is_active_stack_tainted(state) {
        // Clean-room answer 413, part 6: VERIFIED for Retail, INFERRED for the others.
        return Err(rilua::runtime_error(
            "cannot modify function environment from a tainted context",
        ));
    }
    let global = state.global;
    let Some(Val::Function(function)) = caller_function(state) else {
        return Err(environment_change_error());
    };
    let Some(closure) = state.gc.closures.get_mut(function) else {
        return Err(environment_change_error());
    };
    let Closure::Lua(closure) = closure else {
        return Err(environment_change_error());
    };
    closure.env = global;
    Ok(0)
}

fn environment_change_error() -> LuaError {
    LuaError::Runtime(RuntimeError::new(
        "'setfenv' cannot change environment of given object".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    const ENVIRONMENT_SWAP_SETUP: &str = r##"
            local globalEnv = GetGlobalEnvironment()
            globalEnv.CapturedSecureEnv = GetCurrentEnvironment()
            globalEnv.BeforeSwapWasSecure = globalEnv.CapturedSecureEnv ~= globalEnv
            SwapToGlobalEnvironmentReturnCount = select("#", SwapToGlobalEnvironment())
            AfterSwapIsGlobal = GetCurrentEnvironment() == GetGlobalEnvironment()
            SwapProbeValue = "global-after-swap"
            "##;
    const ENVIRONMENT_SWAP_PROBE: &str = r#"
                return BeforeSwapWasSecure,
                       AfterSwapIsGlobal,
                       rawget(_G, "SwapToGlobalEnvironmentReturnCount"),
                       tostring(rawget(_G, "SwapProbeValue")),
                       tostring(rawget(CapturedSecureEnv, "SwapProbeValue"))
                "#;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn environment_helpers_track_and_swap_caller_environment() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec_rilua_secure(ENVIRONMENT_SWAP_SETUP)
            .expect("secure chunk should execute");
        let (before_was_secure, after_is_global, return_count, global_value, secure_value): (
            bool,
            bool,
            i64,
            String,
            String,
        ) = env
            .eval(ENVIRONMENT_SWAP_PROBE)
            .expect("probe result should evaluate");
        assert!(before_was_secure);
        assert!(after_is_global);
        assert_eq!(return_count, 0);
        assert_eq!(global_value, "global-after-swap");
        assert_eq!(secure_value, "nil");
    }

    #[test]
    fn a_tainted_caller_cannot_swap_its_environment() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.exec(
            r#"
            local function swap()
                local ok, message = pcall(SwapToGlobalEnvironment)
                assert(not ok)
                assert(message:find("cannot modify function environment from a tainted context", 1, true), message)
            end
            debug.setobjecttaint(swap, "EnvironmentProbe")
            swap()
            "#,
        )
        .expect("the tainted call should be refused");
    }
}
