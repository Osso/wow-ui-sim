//! Availability of the Trading Post, the Traveler's Log and the tutorials tab for `C_PlayerInfo`.
//! See `docs/specs/encounter-journal-availability.md`.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

const QUERIES: &[(&str, RustFn)] = &[
    ("IsTravelersLogAvailable", is_travelers_log_available),
    ("IsTradingPostAvailable", is_trading_post_available),
    ("IsTutorialsTabAvailable", is_tutorials_tab_available),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PlayerInfo")?;
    for &(name, query) in QUERIES {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetTravelersLogAvailable", set_travelers_log_available)?
        .set_function("SetTradingPostAvailable", set_trading_post_available)?
        .set_function("SetTutorialsTabAvailable", set_tutorials_tab_available)
}

fn push_answer(state: &mut LuaState, read: fn(&SimState) -> bool) -> LuaResult<u32> {
    let available = read(&*borrow_state(state)?);
    state.push(Val::Bool(available));
    Ok(1)
}

fn is_travelers_log_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| sim.player.travelers_log_available)
}

fn is_trading_post_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| sim.forever_startup.trading_post_available)
}

fn is_tutorials_tab_available(state: &mut LuaState) -> LuaResult<u32> {
    push_answer(state, |sim| {
        sim.player.present && sim.forever_startup.tutorials_tab_available
    })
}

fn read_answer(state: &LuaState, input: &str) -> LuaResult<bool> {
    match Val::from_stack(state, 1)? {
        Val::Bool(available) => Ok(available),
        _ => Err(runtime_error(format!(
            "A_Admin.{input}: expected a boolean"
        ))),
    }
}

fn set_travelers_log_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTravelersLogAvailable")?;
    borrow_state_mut(state)?.player.travelers_log_available = available;
    Ok(0)
}

fn set_trading_post_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTradingPostAvailable")?;
    borrow_state_mut(state)?
        .forever_startup
        .trading_post_available = available;
    Ok(0)
}

fn set_tutorials_tab_available(state: &mut LuaState) -> LuaResult<u32> {
    let available = read_answer(state, "SetTutorialsTabAvailable")?;
    borrow_state_mut(state)?
        .forever_startup
        .tutorials_tab_available = available;
    Ok(0)
}
