//! Retail 12.1.5 legacy PerformanceBar globals and protocol input.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolCode {
    Unsupported,
    One,
    Two,
}

impl ProtocolCode {
    pub fn value(self) -> u8 {
        match self {
            Self::Unsupported => 0,
            Self::One => 1,
            Self::Two => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PerformanceProtocolTypes {
    pub home: ProtocolCode,
    pub world: ProtocolCode,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Forever StreamingDocumentation.lua:10–16 declares the numeric getter.
    table_set_rust_fn_static(
        state,
        state.global,
        "GetAvailableBandwidth",
        available_bandwidth,
    )?;
    table_set_rust_fn_static(state, state.global, "GetNetIpTypes", ip_types)?;
    table_set_rust_fn_static(state, state.global, "GetProtocolTypes", protocol_types)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetPerformanceProtocolTypes", set_protocol_types)?
        .set_function("SetPerformanceIpTypes", set_ip_types)
}

fn set_ip_types(state: &mut LuaState) -> LuaResult<u32> {
    let home = read_protocol_code(stack_val(state, 1))?;
    let world = read_protocol_code(stack_val(state, 2))?;
    borrow_state_mut(state)?.performance_inputs.ip_types =
        Some(PerformanceProtocolTypes { home, world });
    Ok(0)
}

fn set_protocol_types(state: &mut LuaState) -> LuaResult<u32> {
    let home = read_protocol_code(stack_val(state, 1))?;
    let world = read_protocol_code(stack_val(state, 2))?;
    borrow_state_mut(state)?.performance_bar_protocol_types =
        Some(PerformanceProtocolTypes { home, world });
    Ok(0)
}

// INFERRED: a supplied snapshot retains both endpoint positions; no snapshot has no results.
fn ip_types(state: &mut LuaState) -> LuaResult<u32> {
    let Some(types) = borrow_state(state)?.performance_inputs.ip_types else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(types.home.value())));
    state.push(Val::Num(f64::from(types.world.value())));
    Ok(2)
}

fn read_protocol_code(value: Val) -> LuaResult<ProtocolCode> {
    match value {
        Val::Num(0.0) => Ok(ProtocolCode::Unsupported),
        Val::Num(1.0) => Ok(ProtocolCode::One),
        Val::Num(2.0) => Ok(ProtocolCode::Two),
        _ => Err(rilua::runtime_error("expected endpoint code 0, 1 or 2")),
    }
}

/// VERIFIED (Retail R88ap.7): the normal path returns one numeric zero.
/// VERIFIED (Forever R88h211): the native value producer returns 0.0 without inputs.
fn available_bandwidth(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// VERIFIED R88ap.8: publish two numeric endpoint codes in endpoint order.
/// INFERRED (simulator mapping): the optional typed input supplies the codes;
/// no input maps to (0, 0).
fn protocol_types(state: &mut LuaState) -> LuaResult<u32> {
    let input = borrow_state(state)?.performance_bar_protocol_types;
    let (home, world) = input.map_or((0, 0), |types| (types.home.value(), types.world.value()));
    state.push(Val::Num(f64::from(home)));
    state.push(Val::Num(f64::from(world)));
    Ok(2)
}
