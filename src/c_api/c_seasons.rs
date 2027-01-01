//! `C_Seasons` of Mists, Era and Anniversary: the season of the realm, which the simulated
//! server supplies. INFERRED: a realm without a season has no season ID.

use super::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Seasons")?;
    table_set_rust_fn_static(state, namespace, "GetActiveSeason", get_active_season)?;
    table_set_rust_fn_static(state, namespace, "HasActiveSeason", has_active_season)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetActiveSeason", set_active_season)
}

fn get_active_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = borrow_state(state)?.active_season;
    state.push(season.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn has_active_season(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.active_season.is_some();
    state.push(Val::Bool(active));
    Ok(1)
}

fn set_active_season(state: &mut LuaState) -> LuaResult<u32> {
    let season = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.active_season = season;
    Ok(0)
}
