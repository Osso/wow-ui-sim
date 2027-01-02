#[cfg(test)]
use rilua::vm::closure::Closure;
#[cfg(test)]
use rilua::vm::closure::RustClosure;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub use sim_base::lua_api::timer_layout::RiluaPendingTimer;
pub use sim_base::lua_api::timer_layout::get_timer_callback;
pub(crate) use sim_base::lua_api::timer_layout::store_timer_callback;
use sim_system::lua_api::timer_layout::LEGACY_RETAIL_TIMER_FLAGS;
#[cfg(not(feature = "timed-signal-maps"))]
use sim_system::lua_api::timer_layout::mark_timed_signal_map_factory_removed;
pub use sim_system::lua_api::timer_layout::remove_timer_callback;
use sim_system::lua_api::timer_layout::timer_after;
use sim_system::lua_api::timer_layout::timer_new_ticker;
use sim_system::lua_api::timer_layout::timer_new_timer;

// ── Layout bridge ─────────────────────────────────────────────────────────────
//
// These RustFns mirror frame rect query methods from `methods_rect.rs`.
// They are registered on the rilua frame metatable (or as globals during
// development) and use `methods::frame_id_from_stack` + `borrow_state`.

/// Helper: resolve the rect for a frame and return (left, bottom, width, height)
/// in WoW UI coordinates, or nil×4 if no rect is available.
///
/// `self` is argument 1 (a frame-backed table). Returns 4 numbers or 0 values.
// ── Layout: public table builder ─────────────────────────────────────────────

/// Register layout query RustFns on an existing table (e.g. the frame
/// metatable). Delegates to `rect_geometry::register_rect_methods_on_table`
/// — kept as a name-compatible wrapper for historical callers.
pub fn register_layout_fns_on_table(
    state: &mut LuaState,
    table: rilua::vm::gc::arena::GcRef<Table>,
) -> LuaResult<()> {
    crate::lua_api::rect_geometry::register_rect_methods_on_table(state, table)
}

// ── register_all ─────────────────────────────────────────────────────────────

/// Register timer and layout RustFns on a rilua VM.
///
/// - `C_Timer` global table with `After`, `NewTicker`, `NewTimer`.
/// - `__rilua_layout_fns` global table with the layout query functions
///   (caller merges these into the frame metatable as appropriate).
///
/// # OnUpdate
///
/// OnUpdate dispatch is already handled by
/// `script_helpers::dispatch_on_update` — no additional registration
/// is needed here.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_c_timer(lua)?;
    register_layout_globals(lua)?;
    if !cfg!(modern_retail_api) {
        // temporary: master's formatter and install point on the classic clients.
        crate::lua_api::string_format_legacy::patch_string_format(lua)?;
    }
    Ok(())
}

/// Register the `C_Timer` global table with the three timer functions.
fn register_c_timer(lua: &mut rilua::Lua) -> LuaResult<()> {
    let retail = crate::client_profile::ACTIVE.uses_retail_model();
    let state = lua.state_mut();
    register_c_timer_functions(state, retail)?;
    #[cfg(feature = "timed-signal-maps")]
    crate::c_api::timed_signal_map::register_c_timer_timed_signal_map(state)?;
    #[cfg(not(feature = "timed-signal-maps"))]
    mark_timed_signal_map_factory_removed(state)?;
    Ok(())
}

fn register_c_timer_functions(state: &mut LuaState, retail: bool) -> LuaResult<()> {
    register_c_timer_member(state, retail, "After", timer_after)?;
    register_c_timer_member(state, retail, "NewTicker", timer_new_ticker)?;
    register_c_timer_member(state, retail, "NewTimer", timer_new_timer)
}

/// Register `__rilua_layout_fns` global table holding the layout query RustFns.
///
/// Callers that build the frame metatable should copy these entries onto it
/// (or set `__rilua_layout_fns` as a fallback `__index` delegate).
fn register_c_timer_member(
    state: &mut LuaState,
    retail: bool,
    member: &str,
    function: rilua::RustFn,
) -> LuaResult<()> {
    if retail && crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_namespace_function_from_r88y(state, "C_Timer", member, function)
    } else if retail {
        crate::c_api::register_namespace_function_with_flags(
            state,
            "C_Timer",
            member,
            function,
            LEGACY_RETAIL_TIMER_FLAGS,
        )
    } else {
        crate::c_api::register_unknown_namespace_function(state, "C_Timer", member, function)
    }
}

fn register_layout_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();

    let layout_ref = state.gc.alloc_table(Table::new());
    register_layout_fns_on_table(state, layout_ref)?;

    let key = state.gc.intern_string(b"__rilua_layout_fns");
    let global = state.global;
    state
        .gc
        .tables
        .get_mut(global)
        .ok_or_else(|| runtime_error("missing global table"))?
        .raw_set(
            Val::Str(key),
            Val::Table(layout_ref),
            &state.gc.string_arena,
        )?;

    Ok(())
}

#[cfg(test)]
mod function_container_tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::methods::call_function_state_multi;

    #[test]
    fn native_timer_functions_accept_and_return_containers() {
        let env = WowLuaEnv::new().unwrap();
        for function in [timer_new_timer, timer_new_ticker] {
            let callback = env
                .eval::<Val>("return C_FunctionContainers.CreateCallback(function() end)")
                .unwrap();
            let result = {
                let mut lua = env.rilua_mut();
                let state = lua.state_mut();
                let callable = Val::Function(state.gc.alloc_closure(Closure::Rust(
                    RustClosure::new(function, "native_timer_container_test"),
                )));
                call_function_state_multi(
                    state,
                    callable,
                    &[Val::Num(3600.0), callback, Val::Num(1.0)],
                )
                .unwrap()
            };
            assert_eq!(result, vec![callback]);
        }
    }
}
