use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::closure::Closure;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;
use rilua::vm::table::Table;
pub use sim_base::lua_api::script_helpers::ScriptBinding;
pub use sim_base::lua_api::script_helpers::ScriptDispatchHandler;
pub(crate) use sim_base::lua_api::script_helpers::build_chained_script_handler;
pub use sim_base::lua_api::script_helpers::call_error_handler_state;
pub(crate) use sim_base::lua_api::script_helpers::call_function_reporting;
pub(crate) use sim_base::lua_api::script_helpers::call_script_hook_protected;
pub(crate) use sim_base::lua_api::script_helpers::current_rust_args;
pub(crate) use sim_base::lua_api::script_helpers::current_traceback;
pub(crate) use sim_base::lua_api::script_helpers::display_text;
pub use sim_base::lua_api::script_helpers::get_dispatch_script;
pub(crate) use sim_base::lua_api::script_helpers::is_layout_script_handler;
pub(crate) use sim_base::lua_api::script_helpers::new_rust_script_closure;
pub use sim_base::lua_api::script_helpers::protected_call_state;
pub use sim_base::lua_api::script_helpers::protected_lua_pcall_state;
pub use sim_base::lua_api::script_helpers::registry_table;
pub(crate) use sim_base::lua_api::script_helpers::registry_value;
pub use sim_base::lua_api::script_helpers::remove_script_binding;
pub use sim_base::lua_api::script_helpers::report_failed_handler_if_marked;
use sim_base::lua_api::script_helpers::retain_trusted_dispatch_handlers;
pub(crate) use sim_base::lua_api::script_helpers::run_script_entry;
pub(crate) use sim_base::lua_api::script_helpers::rust_closure_upvalues;
use sim_base::lua_api::script_helpers::script_frame_table;
use sim_base::lua_api::script_helpers::script_handler_key_ref;
pub(crate) use sim_base::lua_api::script_helpers::set_registry_value;
pub use sim_base::lua_api::script_helpers::set_script_binding;
use sim_base::lua_api::script_helpers::table_get_str_ref;

pub mod error_message;
pub mod event_dispatch;

pub(crate) use error_message::message_text;
pub use event_dispatch::fire_named_event_state;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use event_dispatch::registered_frame_ids;
const ERROR_HANDLER_KEY: &str = "__error_handler";

const DISPATCH_BINDINGS: [ScriptBinding; 3] = [
    ScriptBinding::Precall,
    ScriptBinding::Normal,
    ScriptBinding::Postcall,
];

/// Looks up one handler name for many frames in a dispatch pass, reusing the
/// interned handler key and the per-binding registry tables. A binding table
/// that does not exist yet is looked up again on the next call, so a hook
/// installed mid-pass still applies to later frames.
pub(super) struct ScriptHandlerLookup {
    handler_key: GcRef<LuaString>,
    layout_handler: bool,
    binding_tables: [Option<GcRef<Table>>; 3],
}

impl ScriptHandlerLookup {
    pub(super) fn new(state: &mut LuaState, handler_name: &str) -> Self {
        Self {
            handler_key: script_handler_key_ref(state, handler_name),
            layout_handler: is_layout_script_handler(handler_name),
            binding_tables: [None; 3],
        }
    }

    /// Handlers bound for `widget_id`, in precall, normal, postcall order.
    pub(super) fn handlers(
        &mut self,
        state: &mut LuaState,
        widget_id: u64,
    ) -> Vec<ScriptDispatchHandler> {
        let mut found = Vec::new();
        for (slot, binding) in DISPATCH_BINDINGS.into_iter().enumerate() {
            let Some(scripts) = self.binding_table(state, slot, binding) else {
                continue;
            };
            let Some(handlers) = script_frame_table(state, scripts, widget_id, false) else {
                continue;
            };
            match table_get_str_ref(state, handlers, self.handler_key) {
                Val::Nil => {}
                handler => found.push(ScriptDispatchHandler::read(
                    state,
                    widget_id,
                    self.handler_key,
                    binding,
                    handler,
                )),
            }
        }
        retain_trusted_dispatch_handlers(state, widget_id, self.layout_handler, &mut found);
        found
    }

    fn binding_table(
        &mut self,
        state: &mut LuaState,
        slot: usize,
        binding: ScriptBinding,
    ) -> Option<GcRef<Table>> {
        if self.binding_tables[slot].is_none() {
            self.binding_tables[slot] = registry_table(state, binding.registry_key());
        }
        self.binding_tables[slot]
    }
}

// ── Error handler ───────────────────────────────────────────────────

/// Call the WoW error handler and log to stderr.
pub fn call_error_handler(lua: &mut rilua::Lua, error_msg: &str) {
    call_error_handler_state(lua.state_mut(), error_msg);
}

/// The native error function in front of the `seterrorhandler` function. It has a frame of its
/// own and sets the error callstack height for the handler, unless Lua code has set one.
/// VERIFIED: clean-room answer 408, Retail, PTR, Forever and Mists.
pub fn call_global_error_handler(state: &mut LuaState) -> LuaResult<u32> {
    let message = crate::lua_bridge::stack_val(state, 1);
    let handler = ensure_error_handler(state)?;
    let is_height_unset = borrow_state(state)?.error_callstack_height.is_none();
    if is_height_unset {
        let height = innermost_function_height(state);
        borrow_state_mut(state)?.error_callstack_height = Some(height as f64);
    }
    let base = state.top;
    state.push(handler);
    state.push(message);
    let result = state.call_function(base, 0);
    if is_height_unset {
        borrow_state_mut(state)?.error_callstack_height = None;
    }
    result.map(|()| 0)
}

/// `GetCallstackHeight()` in the innermost Lua function that is no main chunk; 0 without one.
fn innermost_function_height(state: &LuaState) -> usize {
    (1..=state.ci)
        .rev()
        .find(|&level| {
            let Val::Function(function) = state.stack_get(state.call_stack[level].func) else {
                return false;
            };
            matches!(
                state.gc.closures.get(function),
                Some(Closure::Lua(closure)) if closure.proto.line_defined != 0
            )
        })
        .unwrap_or(0)
}

/// Call `function` from a native function and push its results as those of the native function.
pub(crate) fn call_and_push(state: &mut LuaState, function: Val, args: &[Val]) -> LuaResult<u32> {
    let results = crate::lua_api::methods::call_function_state_multi(state, function, args)?;
    let count = results.len() as u32;
    for value in results {
        state.push(value);
    }
    Ok(count)
}

fn ensure_error_handler(state: &mut LuaState) -> rilua::LuaResult<Val> {
    let existing = registry_value(state, ERROR_HANDLER_KEY);
    if existing != Val::Nil {
        return Ok(existing);
    }

    let func = state.load("return function(_msg) end")?;
    let call_base = state.top;
    state.ensure_stack(call_base + 2);
    state.stack_set(call_base, Val::Function(func.gc_ref()));
    state.top = call_base + 1;
    state.call_function(call_base, 1)?;
    let handler = state.stack_get(call_base);
    state.top = call_base;
    set_registry_value(state, ERROR_HANDLER_KEY, handler);
    Ok(handler)
}
