//! Monitors of the simulated host. `Graphics.lua` reads them for the "Monitor" option.
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsMonitor {
    pub name: String,
    pub primary: bool,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetMonitorCount", get_monitor_count)?;
    table_set_rust_fn_static(state, state.global, "GetMonitorName", get_monitor_name)
}

fn get_monitor_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.video_capability_bytes.monitors.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `Graphics.lua` expects a name and a primary flag. No supplied index -> no value.
fn get_monitor_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let monitor = {
        let sim = borrow_state(state)?;
        let monitors = &sim.video_capability_bytes.monitors;
        index.checked_sub(1).and_then(|i| monitors.get(i)).cloned()
    };
    let Some(monitor) = monitor else { return Ok(0) };
    let name = create_string(state, &monitor.name);
    state.push(name);
    state.push(Val::Bool(monitor.primary));
    Ok(2)
}
