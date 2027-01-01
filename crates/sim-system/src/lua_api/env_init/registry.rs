use crate::lua_api::methods::registry_set;

/// rilua's `secureexecuterange` hands each callback error to this function.
/// The client raises it as a warning; the error handler is not called.
pub fn report_callback_error(state: &mut rilua::vm::state::LuaState, error: rilua::Val) {
    let message = crate::lua_api::script_helpers::message_text(state, error);
    crate::lua_api::warnings::report_callback_warning_state(state, message);
}

pub fn register_chained_script_builder(state: &mut rilua::vm::state::LuaState) {
    fn chain_scripts(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
        let first = state.stack_get(state.base);
        let second = state.stack_get(state.base + 1);
        let handler =
            crate::lua_api::script_helpers::build_chained_script_handler(state, first, second);
        state.push(handler);
        Ok(1)
    }

    register_registry_function(state, "__wow_chain_scripts", chain_scripts);
}

pub fn register_registry_function(
    state: &mut rilua::vm::state::LuaState,
    name: &'static str,
    function: rilua::vm::closure::RustFn,
) {
    use rilua::vm::closure::{Closure, RustClosure};

    let closure = Closure::Rust(RustClosure::new(function, name));
    let closure_ref = state.gc.alloc_closure(closure);
    registry_set(state, name, rilua::Val::Function(closure_ref));
}

pub fn register_script_error_reporter(state: &mut rilua::vm::state::LuaState) {
    fn report_script_error(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
        let msg = match state.stack_get(state.base) {
            rilua::Val::Str(s) => state
                .gc
                .string_arena
                .get(s)
                .map(|ls| String::from_utf8_lossy(ls.data()).to_string())
                .unwrap_or_default(),
            other => format!("{other:?}"),
        };
        crate::lua_api::script_helpers::call_error_handler_state(state, &msg);
        Ok(0)
    }

    register_registry_function(state, "__report_script_error", report_script_error);
}
