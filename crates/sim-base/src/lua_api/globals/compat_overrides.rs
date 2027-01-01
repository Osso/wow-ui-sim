use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn record_secure_global_publication_callback(state: &mut LuaState) -> LuaResult<u32> {
    let name = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    record_secure_global_publication(state, &name)?;
    Ok(0)
}

pub fn record_public_global_publication(state: &mut LuaState, name: &str) -> LuaResult<()> {
    record_global_publication(
        state,
        name,
        crate::lua_api::state::NilSymbolEnvironment::Public,
    )
}

pub(crate) fn record_secure_global_publication(state: &mut LuaState, name: &str) -> LuaResult<()> {
    record_global_publication(
        state,
        name,
        crate::lua_api::state::NilSymbolEnvironment::Secure,
    )
}

fn record_global_publication(
    state: &mut LuaState,
    name: &str,
    environment: crate::lua_api::state::NilSymbolEnvironment,
) -> LuaResult<()> {
    if name.is_empty() || name.starts_with("C_") {
        return Ok(());
    }

    let mut sim = borrow_state_mut(state)?;
    let Some(addon_index) = sim.loading_addon_index else {
        return Ok(());
    };
    let publications = match environment {
        crate::lua_api::state::NilSymbolEnvironment::Public => &mut sim.global_publications,
        crate::lua_api::state::NilSymbolEnvironment::Secure => &mut sim.secure_global_publications,
    };
    publications.insert((addon_index, name.to_string()));
    Ok(())
}
