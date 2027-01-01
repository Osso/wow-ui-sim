//! Explicit environment clock. Real elapsed time remains the default.
use super::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use sim_system::lua_api::manual_clock::advance_clock;
use sim_system::lua_api::manual_clock::duration;
use sim_system::lua_api::manual_clock::set_manual_clock;

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetManualClock", set_manual_clock)?
        .set_function("AdvanceTime", advance_time)
}

fn advance_time(state: &mut LuaState) -> LuaResult<u32> {
    let delta = f64::from_stack(state, 1)?;
    let duration = duration(delta)?;
    advance_clock(state, duration)?;
    let taints = super::taint::clear_active_stack_taint(state);
    let result = (|| {
        // The client resolves the layout before the frame updates (clean-room answer 332).
        borrow_state_mut(state)?.ensure_heartbeat_layout_rects();
        super::on_update::fire_state(state, delta)
            .map_err(|error| runtime_error(error.to_string()))?;
        super::manual_timers::drain(state)?;
        Ok(0)
    })();
    super::taint::restore_active_stack_taint(state, taints);
    result
}
