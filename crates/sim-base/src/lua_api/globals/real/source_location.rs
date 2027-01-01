use rilua::Val;
use rilua::vm::closure::Closure;
use rilua::vm::state::LuaState;

/// Put the `file:line: ` of the direct Lua caller before `message`, as `luaL_error` does. A caller
/// that is not a Lua function, for example `pcall`, adds nothing.
pub fn with_caller_position(state: &LuaState, message: String) -> String {
    match caller_position(state) {
        Some(position) => format!("{position}: {message}"),
        None => message,
    }
}

fn caller_position(state: &LuaState) -> Option<String> {
    let caller = state.call_stack[..state.ci].last()?;
    let Val::Function(function) = state.stack_get(caller.func) else {
        return None;
    };
    let Closure::Lua(closure) = state.gc.closures.get(function)? else {
        return None;
    };
    let proto = &closure.proto;
    let line = proto.line_info.get(caller.saved_pc.saturating_sub(1))?;
    Some(format!("{}:{line}", proto.short_source))
}
