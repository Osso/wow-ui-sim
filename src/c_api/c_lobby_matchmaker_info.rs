//! Host-supplied mainline lobby-entry capability, independent of event realm queues.
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_LobbyMatchmakerInfo")?;
    table_set_rust_fn_static(state, ns, "IsInQueue", in_queue)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetQueueFromMainlineEnabled",
        mainline_queue_enabled,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function(
            "SetMainlineLobbyQueueEnabled",
            supply_mainline_queue_enabled,
        )?
        .set_function("SetMainlineLobbyQueued", supply_in_queue)
}

fn mainline_queue_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.game_rules.mainline_lobby_queue_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn supply_mainline_queue_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .game_rules
        .mainline_lobby_queue_enabled = enabled;
    Ok(0)
}

fn in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = borrow_state(state)?.game_rules.mainline_lobby_queued;
    state.push(Val::Bool(queued));
    Ok(1)
}

fn supply_in_queue(state: &mut LuaState) -> LuaResult<u32> {
    let queued = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.game_rules.mainline_lobby_queued = queued;
    Ok(0)
}
