//! INFERRED from selected Retail CharacterSelect.lua:509–519. Native storage unknown.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct UndeleteStatus {
    enabled: bool,
    on_cooldown: bool,
    cooldown: u32,
    remaining: u32,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    LuaApiMut::register_function(state, "GetCharacterUndeleteStatus", get_status)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetCharacterUndeleteStatus", set_status)
}

fn get_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = borrow_state(state)?.glue_state.undelete;
    (
        status.enabled,
        status.on_cooldown,
        status.cooldown,
        status.remaining,
    )
        .into_stack(state)
}

fn set_status(state: &mut LuaState) -> LuaResult<u32> {
    let status = UndeleteStatus {
        enabled: bool::from_stack(state, 1)?,
        on_cooldown: bool::from_stack(state, 2)?,
        cooldown: u32::from_stack(state, 3)?,
        remaining: u32::from_stack(state, 4)?,
    };
    borrow_state_mut(state)?.glue_state.undelete = status;
    dispatch_event_now(state, "CHARACTER_UNDELETE_STATUS_CHANGED", &[])?;
    Ok(0)
}
