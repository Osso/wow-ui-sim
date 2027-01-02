//! `C_Timer.NewTimedSignalMap` backed by simulator timer state.

use crate::c_api::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_system::c_api::timed_signal_map::new_timed_signal_map;
pub(crate) use sim_system::c_api::timed_signal_map::take_due_signals;

pub(crate) fn register_c_timer_timed_signal_map(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::has_secure_publication_table() {
        return crate::c_api::register_namespace_function_from_r88y(
            state,
            "C_Timer",
            "NewTimedSignalMap",
            new_timed_signal_map,
        );
    }

    let c_timer = ensure_namespace(state, "C_Timer")?;
    table_set_rust_fn_static(state, c_timer, "NewTimedSignalMap", new_timed_signal_map)
}
