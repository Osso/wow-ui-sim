use crate::lua_api::methods::create_string;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::registry_set;
use crate::lua_bridge::stack_val;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::protected_globals::Kind;
use sim_base::lua_api::globals::real::protected_globals::RULES;
use sim_base::lua_api::globals::real::protected_globals::SECURECALL_ORIGIN;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::protected_call_refused;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refuse_tainted_caller;
use sim_base::lua_api::globals::real::protected_globals::refused_by_kind;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refused_inside;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

const SET_TABLE_SECURITY_USAGE: &str = "Usage: SetTableSecurityOption(table, option)";

/// Runs a secure-call primitive in the frame of this call, as the client has one
/// frame between caller and callee (clean-room answer 408), and records the
/// outermost tainted caller for `read_caller_origin` while it runs.
pub fn call_recording_origin(
    state: &mut LuaState,
    primitive: fn(&mut LuaState) -> LuaResult<u32>,
) -> LuaResult<u32> {
    let previous = registry_get(state, SECURECALL_ORIGIN);
    let origin = crate::lua_api::taint::current_stack_taint(state);
    if previous == Val::Nil {
        if let Some(origin) = origin {
            let origin = create_string(state, &origin);
            registry_set(state, SECURECALL_ORIGIN, origin);
        }
    }
    let result = primitive(state);
    registry_set(state, SECURECALL_ORIGIN, previous);
    result
}

/// `guard(original, kind)`: a native function that refuses tainted callers.
/// A Lua function would lose its call name in `return TargetUnit(unit)`.
pub fn guard(state: &mut LuaState) -> LuaResult<u32> {
    let original = stack_val(state, 1);
    let kind = stack_val(state, 2);
    let mut closure = RustClosure::new(call_guarded, "protected");
    closure.upvalues = vec![original, kind];
    let guarded = state.gc.alloc_closure(Closure::Rust(closure));
    state.push(Val::Function(guarded));
    Ok(1)
}

fn call_guarded(state: &mut LuaState) -> LuaResult<u32> {
    let (original, kind) = guarded_function(state)
        .ok_or_else(|| rilua::runtime_error("protected function lost its original"))?;
    if refused_by_kind(state, kind)? {
        return Ok(0);
    }
    match native_without_upvalues(state, original) {
        // One frame for guard and function, so argument errors keep the call name.
        Some(function) => function(state),
        None => forward_call(state, original),
    }
}

fn guarded_function(state: &LuaState) -> Option<(Val, Kind)> {
    let Val::Function(running) = state.stack_get(state.call_stack[state.ci].func) else {
        return None;
    };
    match state.gc.closures.get(running)? {
        Closure::Rust(closure) => match closure.upvalues[..] {
            [original, Val::Num(kind)] => Some((original, Kind::from_number(kind)?)),
            _ => None,
        },
        Closure::Lua(_) => None,
    }
}

fn native_without_upvalues(state: &LuaState, function: Val) -> Option<rilua::RustFn> {
    let Val::Function(reference) = function else {
        return None;
    };
    match state.gc.closures.get(reference)? {
        Closure::Rust(closure) if closure.upvalues.is_empty() => Some(closure.func),
        _ => None,
    }
}

/// Calls `function` with the arguments of the running function and returns its results.
fn forward_call(state: &mut LuaState, function: Val) -> LuaResult<u32> {
    let arguments: Vec<_> = (state.base..state.top)
        .map(|i| state.stack_get(i))
        .collect();
    let start = state.top;
    state.push(function);
    for argument in arguments {
        state.push(argument);
    }
    state.call_function(start, rilua::vm::callinfo::LUA_MULTRET)?;
    Ok((state.top - start) as u32)
}

fn set_table_security(state: &mut LuaState) -> LuaResult<u32> {
    if refuse_tainted_caller(state)? {
        return Ok(0);
    }
    if let (Val::Table(_), Val::Num(option)) =
        (state.stack_get(state.base), state.stack_get(state.base + 1))
    {
        let is_integer = option.is_finite() && option.fract() == 0.0;
        let is_in_range = (0.0..=2.0).contains(&option);
        if is_integer && !is_in_range {
            return Err(usage_error(state, 2, SET_TABLE_SECURITY_USAGE));
        }
    }
    let original = registry_get(state, "__sim_original_settablesecurity");
    forward_call(state, original)
}

pub fn install_table_security(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_secret_values() {
        let state = lua.state_mut();
        let key = state.gc.intern_string(b"settablesecurity");
        let original = state
            .gc
            .tables
            .get(state.global)
            .map(|table| table.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        if original != Val::Nil {
            registry_set(state, "__sim_original_settablesecurity", original);
            LuaApiMut::register_function(lua, "settablesecurity", set_table_security)?;
        }
    }
    Ok(())
}

pub fn restriction_wrapper_source() -> String {
    let mut source = String::from(RESTRICTION_WRAPPER);
    for rule in RULES.iter().filter(|rule| rule.before_arguments) {
        if rule.kind != Kind::Policy {
            source.push_str(&format!("wrap({:?}, {})\n", rule.name, rule.kind as u8));
        }
    }
    source
}

const RESTRICTION_WRAPPER: &str = r#"
    local guard = __sim_protected_guard
    __sim_protected_guard = nil
    local function wrap(name, kind)
        local namespace, member = string.match(name, "^([^.]+)%.(.+)$")
        local target, key = _G, name
        if namespace then target, key = _G[namespace], member end
        if type(target) == "table" and type(target[key]) == "function" then
            target[key] = guard(target[key], kind)
        end
    end
"#;
