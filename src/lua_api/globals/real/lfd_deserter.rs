//! INFERRED (R88h127): a supplied absolute GetTime deadline, nil when inactive.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGDeserterExpiration", get_expiration)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLFGDeserterExpiration", set_expiration)
}

fn get_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let expiration = {
        let sim = borrow_state(state)?;
        sim.lfd_deserter_expiration
            .filter(|deadline| *deadline > sim.clock_elapsed().as_secs_f64())
    };
    state.push(expiration.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn set_expiration(state: &mut LuaState) -> LuaResult<u32> {
    let expiration = Option::<f64>::from_stack(state, 1)?;
    if expiration.is_some_and(|deadline| !deadline.is_finite() || deadline < 0.0) {
        return Err(runtime_error(
            "A_Admin.SetLFGDeserterExpiration: invalid deadline",
        ));
    }
    borrow_state_mut(state)?.lfd_deserter_expiration = expiration;
    dispatch_event_now(state, "LFG_COOLDOWNS_UPDATED", &[])?;
    Ok(0)
}
