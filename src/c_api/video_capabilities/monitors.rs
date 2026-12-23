//! Monitors of the simulated host. `Graphics.lua` reads them for the "Monitor" option.
//!
//! VERIFIED on Mists 5.5.4 and PTR 12.1.7 (clean room request 104), INFERRED on the other
//! clients: index 1 is an extra entry, an unnamed copy of the primary monitor. The monitors
//! start at index 2.
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The client reports no name for a monitor with this name.
const UNNAMED: &str = "Generic PnP Monitor";
const MAX_NAME_BYTES: usize = 127;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicsMonitor {
    pub name: String,
    pub primary: bool,
}

/// Scenario: a host with one monitor.
pub(super) fn single_monitor() -> Vec<GraphicsMonitor> {
    vec![GraphicsMonitor {
        name: UNNAMED.into(),
        primary: true,
    }]
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetMonitorCount", get_monitor_count)?;
    table_set_rust_fn_static(state, state.global, "GetMonitorName", get_monitor_name)
}

fn get_monitor_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.video_capability_bytes.monitors.len() + 1;
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `name, isPrimary`. An index outside the list gives nil and false.
fn get_monitor_name(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(index) = stack_val(state, 1) else {
        return Ok(0);
    };
    let (name, primary) = {
        let sim = borrow_state(state)?;
        monitor_entry(&sim.video_capability_bytes.monitors, index as usize)
    };
    let name = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(name);
    state.push(Val::Bool(primary));
    Ok(2)
}

fn monitor_entry(monitors: &[GraphicsMonitor], index: usize) -> (Option<String>, bool) {
    if index == 1 {
        return (None, monitors.iter().any(|monitor| monitor.primary));
    }
    let position = index.wrapping_sub(2);
    match monitors.get(position) {
        Some(monitor) => (presented_name(monitors, position), monitor.primary),
        None => (None, false),
    }
}

/// Monitors with equal names get the suffixes " [1]", " [2]".
fn presented_name(monitors: &[GraphicsMonitor], position: usize) -> Option<String> {
    let name = &monitors[position].name;
    if name == UNNAMED {
        return None;
    }
    let count_in = |list: &[GraphicsMonitor]| list.iter().filter(|m| m.name == *name).count();
    let mut presented = name.clone();
    if count_in(monitors) > 1 {
        presented = format!("{name} [{}]", count_in(&monitors[..=position]));
    }
    presented.truncate(presented.floor_char_boundary(MAX_NAME_BYTES));
    Some(presented)
}
