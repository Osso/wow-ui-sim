use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = crate::lua_bridge::stack_val(state, 1) else {
        return Err(rilua::runtime_error(
            "SetLfrAvailability: expected a Boolean",
        ));
    };
    crate::lua_api::methods::borrow_state_mut(state)?.lfr_availability = Some(enabled);
    Ok(0)
}

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // LFGInfoDocumentation.lua:261 (Retail/Forever), :179 (the classic clients).
    table_set_rust_fn_static(state, namespace, "IsLFREnabled", is_lfr_enabled)
}

fn is_lfr_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let availability = borrow_state(state)?.lfr_availability;
    let enabled = availability.ok_or_else(|| {
        rilua::runtime_error(
            "native-unknown: C_LFGInfo.IsLFREnabled has no supplied availability or documented default",
        )
    })?;
    state.push(Val::Bool(enabled));
    Ok(1)
}
